import { join, } from 'node:path';
import { NO_OPTIONAL_READS, } from './optional-source-reports.ts';
import { surveySources, } from './survey.ts';
import { resolvePaths, } from '../paths.ts';
import { recordedHost, } from '../test-host.ts';
import type { TreeReader, } from '../read-tree.ts';
import {
  DENIED,
  found,
  NOT_FOUND,
  type Found,
} from '../found.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import type { SourceReport, } from '../types.ts';

/**
 Fixture state folder the source survey controls resolve paths in.
 */
const FIXTURE_STATE_DIR = join(scratchRoot(), 'hardware-error-watch-state',);

/**
 A machine whose account may read every counter but not the kernel's buffer or the firmware error tables, and
 which publishes no memory controller: this machine's facts that decide the reports the tests below read.
 */
const HOST: Readonly<Record<string, string>> = {
  '/proc/interrupts': 'MCE: 0 0 x\nMCP: 6 6 y\nTHR: 0 0 z\nDFR: 0 0 w\n',
  '/sys/mc/machinecheck0/check_interval': '300\n',
  '/sys/restrict': '1\n',
};

/**
 A host that refuses the firmware error tables folder no account here may read: the operating system says no,
 and the folder is not absent.
 
 @param base - the recorded host to wrap
 
 @returns the reader, which refuses that listing and answers every other path from the recording

 @example
 ```ts
 const tree = refusingFolders(recordedHost(HOST,).tree,);
 ```
 */
function refusingFolders(base: TreeReader,): TreeReader {
  /**
   The folders this account may not list on this machine.
   */
  const refused: ReadonlySet<string> = new Set([
    '/sys/acpi',
  ]);
  return {
    exists: base.exists,
    read: base.read,
    list: function list(path: string,) {
      return refused.has(path,)
        ? Promise.resolve(DENIED,)
        : base.list(path,);
    },
  };
}

/**
 The survey's answers for a host with no optional command named and no previous boot in the journal.
 
 @param stateDir - a folder to resolve the paths in
 
 @param optional - what a start's run of each optional command gave
 
 @returns one report per source

 @example
 ```ts
 await reportsFor({ stateDir, optional: {}, },);
 ```
 */
async function reportsFor({
  stateDir,
  optional,
}: Readonly<{
  stateDir: string;
  optional: Parameters<typeof surveySources>[0]['optional'];
}>): Promise<readonly SourceReport[]> {
  return await surveySources({
    tree: refusingFolders(recordedHost(HOST,).tree,),
    paths: resolvePaths({
      env: { HARDWARE_ERROR_WATCH_STATE_DIR: stateDir, },
      home: stateDir,
    },),
    commandPath: async function installed(name: string,): Promise<Found<string>> {
      // `smartctl` is installed on this machine and needs root to open a device, which is the source the drive
      // report's absence check is about; every other name is looked for and not found.
      return name === 'smartctl' ? found('/usr/bin/smartctl',) : NOT_FOUND;
    },
    machineCheckCpus: found(1,),
    bootTailLines: found(0,),
    optional,
  },);
}

/**
 One source's report, out of a survey's inventory.
 
 @param reports - the inventory
 
 @param id - the source's name
 
 @returns the report, or the absence when the inventory holds none

 @example
 ```ts
 find(reports, 'kernel-buffer',);
 ```
 */
function find(reports: readonly SourceReport[], id: string,): Found<SourceReport> {
  const report = reports.find((candidate,) => candidate.id === id,);
  return report === undefined ? NOT_FOUND : found(report,);
}

await describe({
  name: surveySources.name,
  children: [
    it({
      name: 'names a source the unit gave a command for and that answered as read, not as not given',
      fn: async function answered() {
        const reports = await reportsFor({
          stateDir: FIXTURE_STATE_DIR,
          optional: {
            'kernel-buffer': found({ answered: true, findings: [], },),
            'drive-error-log': found({ answered: true, findings: [], },),
            'zfs-pool-errors': NOT_FOUND,
          },
        },);
        const buffer = find(reports, 'kernel-buffer',);
        expect(buffer.found,).toBe(true,);
        if (!buffer.found) return;
        expect(buffer.value.state,).toBe('read',);
        const drive = find(reports, 'drive-error-log',);
        expect(drive.found,).toBe(true,);
        if (!drive.found) return;
        expect(drive.value.state,).toBe('read',);
      },
    },),
    it({
      name: 'names a source whose command failed as failed, with what the command said, and never as not given',
      fn: async function failed() {
        const reports = await reportsFor({
          stateDir: FIXTURE_STATE_DIR,
          optional: {
            'kernel-buffer': found({
              answered: false,
              why: 'the command exited 1: read kernel buffer failed: Operation not permitted',
            },),
            'drive-error-log': NOT_FOUND,
            'zfs-pool-errors': found({
              answered: false,
              why: 'the command was ended by a signal before it exited',
            },),
          },
        },);
        const buffer = find(reports, 'kernel-buffer',);
        expect(buffer.found,).toBe(true,);
        if (!buffer.found) return;
        expect(buffer.value.state,).toBe('failed',);
        expect(buffer.value.detail,).toContain('read kernel buffer failed: Operation not permitted',);
        const pool = find(reports, 'zfs-pool-errors',);
        expect(pool.found,).toBe(true,);
        if (!pool.found) return;
        expect(pool.value.state,).toBe('failed',);
        expect(pool.value.detail,).toContain('ended by a signal',);
      },
    },),
    it({
      name: 'names a source nothing was given for as not given, and says what would give it',
      fn: async function notGiven() {
        const reports = await reportsFor({
          stateDir: FIXTURE_STATE_DIR,
          optional: NO_OPTIONAL_READS,
        },);
        for (const id of [
          'kernel-buffer',
          'drive-error-log',
          'zfs-pool-errors',
        ]) {
          const report = find(reports, id,);
          expect(report.found,).toBe(true,);
          if (!report.found) return;
          expect(report.value.state,).toBe('not-given',);
        }
        const buffer = find(reports, 'kernel-buffer',);
        if (!buffer.found) return;
        expect(buffer.value.detail,).toContain('HARDWARE_ERROR_WATCH_KERNEL_BUFFER_COMMAND',);
      },
    },),
  ],
},);
