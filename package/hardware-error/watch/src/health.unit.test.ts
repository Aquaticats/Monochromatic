import {
  mkdtempDisposable,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { setTimeout as delay, } from 'node:timers/promises';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  MILLISECONDS_PER_SECOND,
  POOL_COMMAND_DEADLINE_MS,
} from './constants.ts';
import {
  DENIED,
  NOT_FOUND,
  type Found,
} from './found.ts';
import type { JournalReader, } from './journal-reader.ts';
import type { DesktopNotification, } from '@monochromatic-dev/desktop-notification-core/ts';
import {
  counterPass,
  type PassContext,
} from './pass.ts';
import { resolvePaths, } from './paths.ts';
import { poolPass, } from './pool-health.ts';
import type {
  TreeEntry,
  TreeReader,
} from './read-tree.ts';
import { readCounters, } from './counters.ts';
import { sinceBoot, } from './since-boot.ts';
import { recordedHost, } from './test-host.ts';
import type {
  CounterSnapshot,
  Finding,
  Paths,
} from './types.ts';
import { watch, } from './watch.ts';

/**
 The stand-in command the controls name for zpool status.
 */
const ZPOOL_STAND_IN = join(import.meta.dirname, 'fixtures', 'zpool-status-stand-in.ts',);

/**
 The first line the real command prints when every pool is healthy.
 */
const HEALTHY_POOL_LINE = 'all pools are healthy';

/**
 The boot id of the recorded host, a made-up identifier.
 */
const BOOT_ID = '0b0b0b0b-1c1c-4d2d-8e3e-4f4f4f4f4f4f';

/**
 The path one recorded Btrfs device publishes its error counters at.
 */
const ERROR_STATS_PATH = '/sys/btrfs/the-file-system/devinfo/1/error_stats';

/**
 The recorded host's files, without the Btrfs error stats one test writes.
 */
const HOST: Readonly<Record<string, string>> = {
  '/proc/sys/kernel/random/boot_id': `${BOOT_ID}\n`,
  '/proc/stat': 'cpu 1 2 3\nbtime 1795947535\n',
  '/proc/uptime': '2562.16 70941.80\n',
  '/proc/interrupts': 'MCE: 0 0 x\nMCP: 6 6 y\nTHR: 0 0 z\nDFR: 0 0 w\n',
  '/sys/mc/machinecheck0/check_interval': '300\n',
  '/sys/mc/machinecheck0/ignore_ce': '0\n',
  '/sys/mc/machinecheck0/umc_0/dram_ecc/error_count': '0\n',
  '/sys/pci/0000:01:00.0/aer_dev_correctable': 'RxErr 0\nTOTAL_ERR_COR 0\n',
  '/sys/pci/0000:01:00.0/aer_dev_fatal': 'Undefined 0\nTOTAL_ERR_FATAL 0\n',
};

/**
 One finding keyed the way the watcher keys it, for a context that keeps what was recorded.
 */
type Recorded = {
  readonly findings: Finding[];
  readonly notifications: DesktopNotification[];
  readonly warnings: string[];
  readonly said: Finding[];
};

/**
 Builds the paths one control reads, with the stand-in pool command and the recorded Btrfs root.
 
 @param stateDir - the disposable state folder
 
 @param poolFile - the file the stand-in pool command prints
 
 @returns every path and command the watcher reads

 @example
 ```ts
 const paths = pathsFor({ stateDir, poolFile, },);
 ```
 */
function pathsFor({
  stateDir,
  poolFile,
  markerFile,
}: Readonly<{
  stateDir: string;
  poolFile: string;
  markerFile?: string;
}>): Paths {
  /**
   The stand-in's words: its output file and, when a control passes one, its hang marker file.
   */
  const command = markerFile === undefined
    ? `/usr/bin/env node ${ZPOOL_STAND_IN} ${poolFile}`
    : `/usr/bin/env node ${ZPOOL_STAND_IN} ${poolFile} ${markerFile}`;
  return resolvePaths({
    env: {
      HOME: stateDir,
      HARDWARE_ERROR_WATCH_STATE_DIR: stateDir,
      HARDWARE_ERROR_WATCH_INTERRUPTS_FILE: '/proc/interrupts',
      HARDWARE_ERROR_WATCH_MACHINE_CHECK_ROOT: '/sys/mc',
      HARDWARE_ERROR_WATCH_PCI_ROOT: '/sys/pci',
      HARDWARE_ERROR_WATCH_EDAC_ROOT: '/sys/edac',
      HARDWARE_ERROR_WATCH_PSTORE_ROOT: '/sys/pstore',
      HARDWARE_ERROR_WATCH_ACPI_TABLES_ROOT: '/sys/acpi',
      HARDWARE_ERROR_WATCH_BOOT_ID_FILE: '/proc/sys/kernel/random/boot_id',
      HARDWARE_ERROR_WATCH_PROC_STAT_FILE: '/proc/stat',
      HARDWARE_ERROR_WATCH_UPTIME_FILE: '/proc/uptime',
      HARDWARE_ERROR_WATCH_DMESG_RESTRICT_FILE: '/proc/restrict',
      HARDWARE_ERROR_WATCH_JOURNALCTL: '/bin/true',
      HARDWARE_ERROR_WATCH_BTRFS_ROOT: '/sys/btrfs',
      HARDWARE_ERROR_WATCH_ZPOOL_STATUS_COMMAND: command,
    },
    home: stateDir,
  },);
}

/**
 Builds a pass context whose recorder keeps every finding and warning in memory.
 
 @param tree - the recorded host
 
 @param paths - the paths and command the pass reads
 
 @param recorded - the arrays the pass's findings and warnings go into
 
 @returns the context the counter pass takes

 @example
 ```ts
 const context = contextFor({ tree, paths, recorded, },);
 ```
 */
function contextFor({
  tree,
  paths,
  recorded,
}: Readonly<{
  tree: TreeReader;
  paths: Paths;
  recorded: Recorded;
}>): PassContext {
  return {
    tree,
    paths,
    lookalikes: {},
    countLookalike: function count() {},
    say: function say(finding,) {
      recorded.said.push(finding,);
    },
    record: async function record(finding,) {
      recorded.findings.push(finding,);
      return true;
    },
    warn: function warn(line,) {
      recorded.warnings.push(line,);
    },
  };
}

/**
 One recorded Btrfs error stats text whose named counter is zero.
 
 @param value - the write error count the file holds
 
 @returns the error_stats file text

 @example
 ```ts
 errorStats(2,); // 'write_errs 2\nread_errs 0\n'
 ```
 */
function errorStats(value: number,): string {
  return `write_errs ${String(value,)}\nread_errs 0\nflush_errs 0\ncorrection_errs 0\ngeneration_errs 0\n`;
}

/**
 Wraps a recorded host so listing a path with no recorded children answers the absence, which is what
 the live reader answers for a folder that is not there (such as `/sys/fs/btrfs/features/devinfo`).
 
 @param base - the recorded host's reader
 
 @returns a reader that distinguishes an absent folder from an empty one

 @example
 ```ts
 const tree = withAbsentFolders(recordedHost(HOST,).tree,);
 ```
 */
function withAbsentFolders(base: TreeReader,): TreeReader {
  return {
    exists: base.exists,
    read: base.read,
    list: async function list(path: string,): Promise<Found<readonly TreeEntry[]>> {
      /**
       The recorded children the base reader answers for this path.
       */
      const listed = await base.list(path,);
      if (!listed.found) return listed;
      /**
       Whether the recorded folder has any child and exists at all.
       */
      const empty = listed.value.length === 0;
      const present = await base.exists(path,);
      if (empty && (!present)) return NOT_FOUND;
      return listed;
    },
  };
}

/**
 Wraps a recorded host so one file's read is refused, as an account that may not read it sees.
 
 @param base - the recorded host's reader
 
 @param denied - a mutable flag the test turns off to let the read answer
 
 @returns the reader that refuses the error stats file while the flag is set

 @example
 ```ts
 const tree = refusingErrorStats({ base, denied, },);
 ```
 */
function refusingErrorStats({
  base,
  denied,
}: Readonly<{
  base: TreeReader;
  denied: { value: boolean };
}>): TreeReader {
  return {
    exists: base.exists,
    list: function list(path: string,): Promise<Found<readonly TreeEntry[]>> {
      return base.list(path,);
    },
    read: function read(path: string,): Promise<Found<string>> {
      if (denied.value && (path === ERROR_STATS_PATH)) return Promise.resolve(DENIED,);
      return base.read(path,);
    },
  };
}

/**
 Wraps a recorded host so one file system's devinfo folder listing is refused, as an account that may not
 read it sees.
 
 @param base - the recorded host's reader
 
 @param deniedPath - the devinfo folder path to refuse
 
 @param denied - a mutable flag the test turns off to let the listing answer
 
 @returns the reader that refuses that devinfo listing while the flag is set

 @example
 ```ts
 const tree = refusingDevinfo({ base, deniedPath: '/sys/btrfs/x/devinfo', denied, },);
 ```
 */
function refusingDevinfo({
  base,
  deniedPath,
  denied,
}: Readonly<{
  base: TreeReader;
  deniedPath: string;
  denied: { value: boolean };
}>): TreeReader {
  return {
    exists: base.exists,
    read: base.read,
    list: function list(path: string,): Promise<Found<readonly TreeEntry[]>> {
      if (denied.value && (path === deniedPath)) return Promise.resolve(DENIED,);
      return base.list(path,);
    },
  };
}

/**
 A journal that hands back nothing and ends its follower when the signal fires.
 
 @param options - the flags asked for, where records go and the watch's signal
 
 @returns how many records it handed back

 @example
 ```ts
 await quietJournal({ flags: ['--follow'], onRecord, signal, },);
 ```
 */
async function quietJournal({
  flags,
  signal,
}: Parameters<JournalReader>[0],): Promise<Found<number>> {
  if (flags.includes('--follow',)) {
    await new Promise<void>(function wait(resolve,) {
      signal.addEventListener(
        'abort',
        function end() {
          resolve();
        },
        { once: true, },
      );
    },);
  }
  return {
    found: true,
    value: 0,
  };
}

await describe({
  name: '',
  children: [
    describe({
      name: 'pool health and Btrfs error counts at the counter pass',
      children: [
        it({
          name: 'records a first pool reading that is not clean as hard evidence, and stays silent when the first reading is clean',
          fn: async function poolFirstReading() {
            await using folder = await mkdtempDisposable(join(scratchRoot(), 'health-pool-first-',),);
            const poolFile = join(folder.path, 'pool.txt',);
            const paths = pathsFor({
              stateDir: join(folder.path, 'state',),
              poolFile,
            },);
            const host = recordedHost({
              ...HOST,
              [ERROR_STATS_PATH]: errorStats(0,),
            },);
            const previous = await readCounters({
              tree: host.tree,
              paths,
            },);
            await writeFile(poolFile, `${HEALTHY_POOL_LINE}\n`, 'utf8',);
            const clean = { findings: [], notifications: [], warnings: [], said: [], } as Recorded;
            await counterPass({
              context: contextFor({
                tree: host.tree,
                paths,
                recorded: clean,
              },),
              previous,
              at: '2026-11-29T06:00:00-05:00',
            },);
            expect(clean.findings,).toEqual([],);
            await writeFile(poolFile, '  pool: zpcachyos\n state: DEGRADED\n', 'utf8',);
            const dirty = { findings: [], notifications: [], warnings: [], said: [], } as Recorded;
            await counterPass({
              context: contextFor({
                tree: host.tree,
                paths,
                recorded: dirty,
              },),
              previous,
              at: '2026-11-29T06:00:00-05:00',
            },);
            expect(dirty.findings,).toHaveLength(1,);
            expect(dirty.findings[0]?.kind,).toBe('zfs-pool-health',);
            expect(dirty.findings[0]?.verdict,).toBe('attested',);
            expect(dirty.findings[0]?.message,).toContain('not clean at its start',);
            expect(dirty.findings[0]?.message,).toContain('pool: zpcachyos',);
          },
        },),
        it({
          name: 'records every later change of the pool health line, from healthy to unhealthy and back',
          fn: async function poolChanges() {
            await using folder = await mkdtempDisposable(join(scratchRoot(), 'health-pool-change-',),);
            const poolFile = join(folder.path, 'pool.txt',);
            const paths = pathsFor({
              stateDir: join(folder.path, 'state',),
              poolFile,
            },);
            const host = recordedHost({
              ...HOST,
              [ERROR_STATS_PATH]: errorStats(0,),
            },);
            const initial = await readCounters({
              tree: host.tree,
              paths,
            },);
            await writeFile(poolFile, `${HEALTHY_POOL_LINE}\n`, 'utf8',);
            const first = { findings: [], notifications: [], warnings: [], said: [], } as Recorded;
            const clean = await counterPass({
              context: contextFor({
                tree: host.tree,
                paths,
                recorded: first,
              },),
              previous: initial,
              at: '2026-11-29T06:00:00-05:00',
            },);
            await writeFile(poolFile, '  pool: zpcachyos\n state: DEGRADED\n', 'utf8',);
            const second = { findings: [], notifications: [], warnings: [], said: [], } as Recorded;
            const degraded = await counterPass({
              context: contextFor({
                tree: host.tree,
                paths,
                recorded: second,
              },),
              previous: clean,
              at: '2026-11-29T06:01:00-05:00',
            },);
            expect(first.findings,).toEqual([],);
            expect(second.findings,).toHaveLength(1,);
            expect(second.findings[0]?.message,).toContain('changed from',);
            expect(second.findings[0]?.message,).toContain(HEALTHY_POOL_LINE,);
            expect(second.findings[0]?.message,).toContain('pool: zpcachyos',);
            await writeFile(poolFile, `${HEALTHY_POOL_LINE}\n`, 'utf8',);
            const third = { findings: [], notifications: [], warnings: [], said: [], } as Recorded;
            await counterPass({
              context: contextFor({
                tree: host.tree,
                paths,
                recorded: third,
              },),
              previous: degraded,
              at: '2026-11-29T06:02:00-05:00',
            },);
            expect(third.findings,).toHaveLength(1,);
            expect(third.findings[0]?.message,).toContain('changed from',);
            expect(third.findings[0]?.message,).toContain('pool: zpcachyos',);
            expect(third.findings[0]?.message,).toContain(HEALTHY_POOL_LINE,);
          },
        },),
        it({
          name: 'records a non-zero Btrfs error line as hard evidence at its first reading and on every later change, and stays silent while it is zero',
          fn: async function btrfsReadings() {
            await using folder = await mkdtempDisposable(join(scratchRoot(), 'health-btrfs-',),);
            const poolFile = join(folder.path, 'pool.txt',);
            await writeFile(poolFile, `${HEALTHY_POOL_LINE}\n`, 'utf8',);
            const paths = pathsFor({
              stateDir: join(folder.path, 'state',),
              poolFile,
            },);
            const host = recordedHost({
              ...HOST,
              [ERROR_STATS_PATH]: errorStats(0,),
            },);
            const initial = await readCounters({
              tree: host.tree,
              paths,
            },);
            const first = { findings: [], notifications: [], warnings: [], said: [], } as Recorded;
            const clean = await counterPass({
              context: contextFor({
                tree: host.tree,
                paths,
                recorded: first,
              },),
              previous: initial,
              at: '2026-11-29T06:00:00-05:00',
            },);
            expect(first.findings,).toEqual([],);
            const dirtyHost = recordedHost({
              ...HOST,
              [ERROR_STATS_PATH]: errorStats(2,),
            },);
            const second = { findings: [], notifications: [], warnings: [], said: [], } as Recorded;
            const dirty = await counterPass({
              context: contextFor({
                tree: dirtyHost.tree,
                paths,
                recorded: second,
              },),
              previous: clean,
              at: '2026-11-29T06:01:00-05:00',
            },);
            expect(second.findings,).toHaveLength(1,);
            expect(second.findings[0]?.kind,).toBe('btrfs-error-stats',);
            expect(second.findings[0]?.verdict,).toBe('attested',);
            expect(second.findings[0]?.message,).toContain('write_errs 2',);
            const third = { findings: [], notifications: [], warnings: [], said: [], } as Recorded;
            const worseHost = recordedHost({
              ...HOST,
              [ERROR_STATS_PATH]: errorStats(3,),
            },);
            const worse = await counterPass({
              context: contextFor({
                tree: worseHost.tree,
                paths,
                recorded: third,
              },),
              previous: dirty,
              at: '2026-11-29T06:02:00-05:00',
            },);
            expect(third.findings,).toHaveLength(1,);
            expect(third.findings[0]?.message,).toContain('changed from',);
            expect(third.findings[0]?.message,).toContain('write_errs 2',);
            expect(third.findings[0]?.message,).toContain('write_errs 3',);
            const fourth = { findings: [], notifications: [], warnings: [], said: [], } as Recorded;
            await counterPass({
              context: contextFor({
                tree: host.tree,
                paths,
                recorded: fourth,
              },),
              previous: worse,
              at: '2026-11-29T06:03:00-05:00',
            },);
            expect(fourth.findings,).toHaveLength(1,);
            expect(fourth.findings[0]?.message,).toContain('changed from',);
            expect(fourth.findings[0]?.message,).toContain('write_errs 3',);
            const fresh = { findings: [], notifications: [], warnings: [], said: [], } as Recorded;
            await counterPass({
              context: contextFor({
                tree: dirtyHost.tree,
                paths,
                recorded: fresh,
              },),
              previous: initial,
              at: '2026-11-29T06:04:00-05:00',
            },);
            expect(fresh.findings,).toHaveLength(1,);
            expect(fresh.findings[0]?.message,).toContain('not clean at its start',);
          },
        },),
        it({
          name: 'says a pool that cannot be read once with its reason, never records it as clean, and reports the first readable bad reading',
          fn: async function poolUnreadable() {
            await using folder = await mkdtempDisposable(join(scratchRoot(), 'health-pool-unreadable-',),);
            const poolFile = join(folder.path, 'missing-pool.txt',);
            const paths = pathsFor({
              stateDir: join(folder.path, 'state',),
              poolFile,
            },);
            const host = recordedHost({
              ...HOST,
              [ERROR_STATS_PATH]: errorStats(0,),
            },);
            const initial = await readCounters({
              tree: host.tree,
              paths,
            },);
            const first = { findings: [], notifications: [], warnings: [], said: [], } as Recorded;
            const unreadable = await counterPass({
              context: contextFor({
                tree: host.tree,
                paths,
                recorded: first,
              },),
              previous: initial,
              at: '2026-11-29T06:00:00-05:00',
            },);
            expect(first.findings,).toEqual([],);
            expect(first.warnings,).toHaveLength(1,);
            expect(first.warnings[0],).toContain('zfs-pool-health',);
            expect(first.warnings[0],).toContain('not read as clean',);
            const second = { findings: [], notifications: [], warnings: [], said: [], } as Recorded;
            const still = await counterPass({
              context: contextFor({
                tree: host.tree,
                paths,
                recorded: second,
              },),
              previous: unreadable,
              at: '2026-11-29T06:01:00-05:00',
            },);
            expect(second.warnings,).toEqual([],);
            expect(second.findings,).toEqual([],);
            await writeFile(join(folder.path, 'missing-pool.txt',), '  pool: zpcachyos\n state: DEGRADED\n', 'utf8',);
            const third = { findings: [], notifications: [], warnings: [], said: [], } as Recorded;
            await counterPass({
              context: contextFor({
                tree: host.tree,
                paths,
                recorded: third,
              },),
              previous: still,
              at: '2026-11-29T06:02:00-05:00',
            },);
            expect(third.findings,).toHaveLength(1,);
            expect(third.findings[0]?.message,).toContain('not clean at its start',);
          },
        },),
        it({
          name: 'says a Btrfs error file that cannot be read once with its reason, never records it as clean, and reports the first readable bad reading',
          fn: async function btrfsUnreadable() {
            await using folder = await mkdtempDisposable(join(scratchRoot(), 'health-btrfs-unreadable-',),);
            const poolFile = join(folder.path, 'pool.txt',);
            await writeFile(poolFile, `${HEALTHY_POOL_LINE}\n`, 'utf8',);
            const paths = pathsFor({
              stateDir: join(folder.path, 'state',),
              poolFile,
            },);
            const denied = { value: true, };
            const host = recordedHost({
              ...HOST,
              [ERROR_STATS_PATH]: errorStats(0,),
            },);
            const tree = refusingErrorStats({
              base: host.tree,
              denied,
            },);
            const initial = await readCounters({
              tree,
              paths,
            },);
            const first = { findings: [], notifications: [], warnings: [], said: [], } as Recorded;
            const unreadable = await counterPass({
              context: contextFor({
                tree,
                paths,
                recorded: first,
              },),
              previous: initial,
              at: '2026-11-29T06:00:00-05:00',
            },);
            expect(first.findings,).toEqual([],);
            expect(first.warnings,).toHaveLength(1,);
            expect(first.warnings[0],).toContain('btrfs-error-stats',);
            expect(first.warnings[0],).toContain('refused');
            expect(first.warnings[0],).toContain('not read as clean',);
            const second = { findings: [], notifications: [], warnings: [], said: [], } as Recorded;
            const still = await counterPass({
              context: contextFor({
                tree,
                paths,
                recorded: second,
              },),
              previous: unreadable,
              at: '2026-11-29T06:01:00-05:00',
            },);
            expect(second.warnings,).toEqual([],);
            denied.value = false;
            const dirtyTree = recordedHost({
              ...HOST,
              [ERROR_STATS_PATH]: errorStats(2,),
            },).tree;
            const third = { findings: [], notifications: [], warnings: [], said: [], } as Recorded;
            await counterPass({
              context: contextFor({
                tree: dirtyTree,
                paths,
                recorded: third,
              },),
              previous: still,
              at: '2026-11-29T06:02:00-05:00',
            },);
            expect(third.findings,).toHaveLength(1,);
            expect(third.findings[0]?.message,).toContain('not clean at its start',);
            expect(third.findings[0]?.message,).toContain('write_errs 2',);
          },
        },),
        it({
          name: 'shows a non-clean pool at critical urgency through the watcher, records it once, and counts it in since-boot',
          fn: async function watcherShows() {
            await using folder = await mkdtempDisposable(join(scratchRoot(), 'health-watch-',),);
            const stateDir = join(folder.path, 'state',);
            const poolFile = join(folder.path, 'pool.txt',);
            await writeFile(poolFile, '  pool: zpcachyos\n state: DEGRADED\n', 'utf8',);
            const paths = pathsFor({
              stateDir,
              poolFile,
            },);
            const notifications: DesktopNotification[] = [];
            const controller = new AbortController();
            const ending = setTimeout(function stop() {
              controller.abort();
            }, 3_000,);
            await watch({
              env: {
                HOME: folder.path,
                HARDWARE_ERROR_WATCH_STATE_DIR: stateDir,
                HARDWARE_ERROR_WATCH_INTERRUPTS_FILE: '/proc/interrupts',
                HARDWARE_ERROR_WATCH_MACHINE_CHECK_ROOT: '/sys/mc',
                HARDWARE_ERROR_WATCH_PCI_ROOT: '/sys/pci',
                HARDWARE_ERROR_WATCH_EDAC_ROOT: '/sys/edac',
                HARDWARE_ERROR_WATCH_PSTORE_ROOT: '/sys/pstore',
                HARDWARE_ERROR_WATCH_ACPI_TABLES_ROOT: '/sys/acpi',
                HARDWARE_ERROR_WATCH_BOOT_ID_FILE: '/proc/sys/kernel/random/boot_id',
                HARDWARE_ERROR_WATCH_PROC_STAT_FILE: '/proc/stat',
                HARDWARE_ERROR_WATCH_UPTIME_FILE: '/proc/uptime',
                HARDWARE_ERROR_WATCH_DMESG_RESTRICT_FILE: '/proc/restrict',
                HARDWARE_ERROR_WATCH_JOURNALCTL: '/bin/true',
                HARDWARE_ERROR_WATCH_BTRFS_ROOT: '/sys/btrfs',
                HARDWARE_ERROR_WATCH_ZPOOL_STATUS_COMMAND: `/usr/bin/env node ${ZPOOL_STAND_IN} ${poolFile}`,
              },
              tree: recordedHost({
                ...HOST,
                [ERROR_STATS_PATH]: errorStats(0,),
              },).tree,
              signal: controller.signal,
              journal: quietJournal,
              post: async function keep(notification: DesktopNotification,) {
                notifications.push(notification,);
              },
              counterIntervalMs: 60_000,
            },);
            clearTimeout(ending,);
            try {
              await readFile(paths.matchesLog, 'utf8',);
            }
            catch (error) {
              throw new Error(
                `the watcher wrote no matches log: ${String(error,)}`,
                { cause: error, },
              );
            }
            const recorded = (await readFile(paths.matchesLog, 'utf8',))
              .trim()
              .split('\n',)
              .map(function parse(line,): Finding {
                return JSON.parse(line,) as Finding;
              },);
            expect(recorded,).toHaveLength(1,);
            expect(recorded[0]?.kind,).toBe('zfs-pool-health',);
            expect(recorded[0]?.verdict,).toBe('attested',);
            expect(recorded[0]?.screen,).toBe('critical',);
            expect(notifications,).toHaveLength(1,);
            expect(notifications[0]?.urgency,).toBe('critical',);
            const report = await sinceBoot({
              tree: recordedHost({
                ...HOST,
                [ERROR_STATS_PATH]: errorStats(0,),
              },).tree,
              paths,
              lookUp: async function none() {
                return { found: false, };
              },
            },);
            expect(report.findings,).toHaveLength(1,);
            expect(report.lines.join('\n',),).toContain('1 attested zfs-pool-health',);
          },
        },),
        it({
          name: 'passes over features beside a clean file system and reports no failed source',
          fn: async function featuresBesideClean() {
            await using folder = await mkdtempDisposable(join(scratchRoot(), 'health-btrfs-features-clean-',),);
            const poolFile = join(folder.path, 'pool.txt',);
            await writeFile(poolFile, `${HEALTHY_POOL_LINE}\n`, 'utf8',);
            const paths = pathsFor({
              stateDir: join(folder.path, 'state',),
              poolFile,
            },);
            const tree = withAbsentFolders(recordedHost({
              ...HOST,
              '/sys/btrfs/features/acl': '1\n',
              '/sys/btrfs/features/block_group_tree': '1\n',
              '/sys/btrfs/features/compress_zstd': '1\n',
              [ERROR_STATS_PATH]: errorStats(0,),
            },).tree,);
            const previous = await readCounters({
              tree,
              paths,
            },);
            const recorded = { findings: [], notifications: [], warnings: [], said: [], } as Recorded;
            const snapshot = await counterPass({
              context: contextFor({
                tree,
                paths,
                recorded,
              },),
              previous,
              at: '2026-11-29T06:00:00-05:00',
            },);
            expect(recorded.findings,).toEqual([],);
            expect(recorded.warnings,).toEqual([],);
            expect(snapshot.btrfsErrorStats?.unreadable ?? '',).toBe('',);
            expect(snapshot.btrfsErrorStats?.fileSystems,).toHaveLength(1,);
            expect(snapshot.btrfsErrorStats?.fileSystems?.[0]?.lastNonZero,).toBe('',);
          },
        },),
        it({
          name: 'records a non-zero count in a file system beside features',
          fn: async function featuresBesideDirty() {
            await using folder = await mkdtempDisposable(join(scratchRoot(), 'health-btrfs-features-dirty-',),);
            const poolFile = join(folder.path, 'pool.txt',);
            await writeFile(poolFile, `${HEALTHY_POOL_LINE}\n`, 'utf8',);
            const paths = pathsFor({
              stateDir: join(folder.path, 'state',),
              poolFile,
            },);
            const tree = withAbsentFolders(recordedHost({
              ...HOST,
              '/sys/btrfs/features/acl': '1\n',
              '/sys/btrfs/features/block_group_tree': '1\n',
              '/sys/btrfs/features/compress_zstd': '1\n',
              [ERROR_STATS_PATH]: errorStats(2,),
            },).tree,);
            const previous = await readCounters({
              tree,
              paths,
            },);
            const recorded = { findings: [], notifications: [], warnings: [], said: [], } as Recorded;
            await counterPass({
              context: contextFor({
                tree,
                paths,
                recorded,
              },),
              previous,
              at: '2026-11-29T06:00:00-05:00',
            },);
            expect(recorded.warnings,).toEqual([],);
            expect(recorded.findings,).toHaveLength(1,);
            expect(recorded.findings[0]?.kind,).toBe('btrfs-error-stats',);
            expect(recorded.findings[0]?.message,).toContain('write_errs 2',);
          },
        },),
        it({
          name: 'records one readable file system\'s non-zero count and names another unreadable file system once',
          fn: async function oneReadableOneUnreadable() {
            await using folder = await mkdtempDisposable(join(scratchRoot(), 'health-btrfs-two-systems-',),);
            const poolFile = join(folder.path, 'pool.txt',);
            await writeFile(poolFile, `${HEALTHY_POOL_LINE}\n`, 'utf8',);
            const paths = pathsFor({
              stateDir: join(folder.path, 'state',),
              poolFile,
            },);
            const base = withAbsentFolders(recordedHost({
              ...HOST,
              '/sys/btrfs/features/acl': '1\n',
              '/sys/btrfs/good-file-system/devinfo/1/error_stats': errorStats(2,),
              '/sys/btrfs/unreadable-file-system/devinfo/1/error_stats': errorStats(0,),
            },).tree,);
            const denied = { value: true, };
            const tree = refusingDevinfo({
              base,
              deniedPath: '/sys/btrfs/unreadable-file-system/devinfo',
              denied,
            },);
            const previous = await readCounters({
              tree,
              paths,
            },);
            const recorded = { findings: [], notifications: [], warnings: [], said: [], } as Recorded;
            const first = await counterPass({
              context: contextFor({
                tree,
                paths,
                recorded,
              },),
              previous,
              at: '2026-11-29T06:00:00-05:00',
            },);
            expect(recorded.findings,).toHaveLength(1,);
            expect(recorded.findings[0]?.kind,).toBe('btrfs-error-stats',);
            expect(recorded.findings[0]?.message,).toContain('write_errs 2',);
            expect(recorded.warnings,).toHaveLength(1,);
            expect(recorded.warnings[0],).toContain('btrfs-error-stats',);
            expect(recorded.warnings[0],).toContain('the file system',);
            expect(recorded.warnings[0],).toContain('refused');
            expect(recorded.warnings[0],).not.toContain('unreadable-file-system',);
            expect(first.btrfsErrorStats?.fileSystems,).toHaveLength(2,);
            const second = await counterPass({
              context: contextFor({
                tree,
                paths,
                recorded,
              },),
              previous: first,
              at: '2026-11-29T06:01:00-05:00',
            },);
            expect(recorded.warnings,).toHaveLength(1,);
            expect(recorded.findings,).toHaveLength(1,);
            expect(second.btrfsErrorStats?.fileSystems,).toHaveLength(2,);
            denied.value = false;
          },
        },),
        it({
          name: 'records a rising counter before a pool command that never exits reaches its deadline, says so once, and later passes run',
          timeout: 15_000,
          fn: async function poolDeadline() {
            /**
             The deadline this control gives the pool command, short so the test runs quickly.
             */
            const TEST_POOL_DEADLINE_MS = 500;
            await using folder = await mkdtempDisposable(join(scratchRoot(), 'health-pool-deadline-',),);
            const stateDir = join(folder.path, 'state',);
            const poolFile = join(folder.path, 'pool.txt',);
            const markerFile = join(folder.path, 'pool.marker',);
            await writeFile(poolFile, `${HEALTHY_POOL_LINE}\n`, 'utf8',);
            await writeFile(markerFile, 'hang\n', 'utf8',);
            const paths = pathsFor({
              stateDir,
              poolFile,
              markerFile,
            },);
            const cleanHost = recordedHost({
              ...HOST,
              [ERROR_STATS_PATH]: errorStats(0,),
            },);
            const baseline = await readCounters({
              tree: cleanHost.tree,
              paths,
            },);
            /**
             The snapshot the pass compares with, whose last readable pool line must survive a hang.
             */
            const previous: CounterSnapshot = {
              ...baseline,
              poolHealth: { lastLine: HEALTHY_POOL_LINE, },
            };
            /**
             A host whose MCE row rose between the baseline and this pass.
             */
            const risingHost = recordedHost({
              ...HOST,
              '/proc/interrupts': 'MCE: 1 0 x\nMCP: 6 6 y\nTHR: 0 0 z\nDFR: 0 0 w\n',
              [ERROR_STATS_PATH]: errorStats(0,),
            },);
            const recorded = { findings: [], notifications: [], warnings: [], said: [], } as Recorded;
            const controller = new AbortController();
            const pass = counterPass({
              context: contextFor({
                tree: risingHost.tree,
                paths,
                recorded,
              },),
              previous,
              at: '2026-11-29T06:00:00-05:00',
              signal: controller.signal,
              poolDeadlineMs: TEST_POOL_DEADLINE_MS,
            },);
            /**
             Whether the pass returned before six times its own pool deadline.
             */
            const completed = await Promise.race([
              pass.then(function settled(snapshot,) {
                return { timedOut: false, snapshot, };
              },),
              delay(TEST_POOL_DEADLINE_MS * 6,)
                .then(function timedOut() {
                  return { timedOut: true, snapshot: previous, };
                },),
            ],);
            if (completed.timedOut) controller.abort();
            const snapshot = completed.timedOut
              ? await pass
              : completed.snapshot;
            expect(completed.timedOut,).toBe(false,);
            expect(recorded.findings
              .some(function isRisingMce(finding,) {
                return (finding.kind === 'interrupt-counter') && (finding.message === 'MCE: 0 -> 1');
              },),).toBe(true,);
            expect(recorded.warnings,).toHaveLength(1,);
            expect(recorded.warnings[0],).toContain('zfs-pool-health',);
            expect(recorded.warnings[0],).toContain('did not answer within');
            expect(recorded.warnings[0],).toContain(`${String(TEST_POOL_DEADLINE_MS / MILLISECONDS_PER_SECOND,)} s`,);
            expect(snapshot.poolHealth?.lastLine,).toBe(HEALTHY_POOL_LINE,);
            expect(snapshot.poolHealth?.unreadable ?? '',).toContain('did not answer within');
            /**
             A second pass while the pool still hangs, proving the following pass runs and the failure is said once.
             */
            const second = await counterPass({
              context: contextFor({
                tree: risingHost.tree,
                paths,
                recorded,
              },),
              previous: snapshot,
              at: '2026-11-29T06:01:00-05:00',
              poolDeadlineMs: TEST_POOL_DEADLINE_MS,
            },);
            expect(recorded.warnings,).toHaveLength(1,);
            expect(recorded.findings,).toHaveLength(1,);
            expect(second.poolHealth?.lastLine,).toBe(HEALTHY_POOL_LINE,);
            // The pool answers again, and takes longer than the hung passes were given, as a healthy command can
            // on a busy machine. The pass that reads it therefore keeps the shipped bound.
            await writeFile(markerFile, `after ${String(TEST_POOL_DEADLINE_MS * 2,)}\n`, 'utf8',);
            await writeFile(poolFile, '  pool: zpcachyos\n state: DEGRADED\n', 'utf8',);
            /**
             A third pass once the pool answers, which compares with the last readable line the hangs kept.
             */
            const third = await counterPass({
              context: contextFor({
                tree: risingHost.tree,
                paths,
                recorded,
              },),
              previous: second,
              at: '2026-11-29T06:02:00-05:00',
            },);
            expect(recorded.warnings,).toHaveLength(1,);
            expect(third.poolHealth?.lastLine,).toContain('pool: zpcachyos',);
            expect(recorded.findings
              .some(function isChangedPool(finding,) {
                return (finding.kind === 'zfs-pool-health') && finding.message.includes('changed from');
              },),).toBe(true,);
          },
        },),
      ],
    },),
  ],
},);

await describe({
  name: poolPass.name,
  children: [
    it({
      name: 'says nothing about a pool command that the stop of the watch ended, and keeps what it knew',
      fn: async function stopped() {
        const controller = new AbortController();
        /**
         The read, whose command is running when the stop comes.
         */
        const reading = poolPass({
          words: ['/bin/sleep', '30',],
          previous: { lastLine: HEALTHY_POOL_LINE, },
          at: '2026-11-29T06:00:00-05:00',
          signal: controller.signal,
          deadlineMs: POOL_COMMAND_DEADLINE_MS,
        },);
        controller.abort();
        expect(await reading,).toEqual({
          snapshot: { lastLine: HEALTHY_POOL_LINE, },
          finding: NOT_FOUND,
        },);
      },
    },),
  ],
},);
