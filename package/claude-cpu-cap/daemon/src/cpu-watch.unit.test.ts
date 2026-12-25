import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';
import { wait, } from '@monochromatic-dev/async-time-core/ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  DEFAULT_IO_WEIGHT,
  PERIOD_USEC,
} from '../dist/final/node/index.mjs';
import {
  makeHost,
  TOOL_CGROUP_LEAF,
} from './test-fixture.ts';

/**
 Path of the watcher entry point.
 */
const WATCHER = join(import.meta.dirname, '..', 'dist', 'final', 'node', 'cpu-watch.mjs',);

/**
 How long the smoke test lets the watcher run before stopping it, in milliseconds; two passes plus slack.
 */
const RUN_MS = 5_500;

/**
 Thread count the smoke test's cap file asks for. The watcher refuses a count above the host's own, so this is one every
 host has; it also differs from the default, so the quota shows the watcher read the file.
 */
const CAP_THREADS = 1;

await describe({
  name: 'cpu-watch',
  children: [
    it({
      name: 'starts on fixture paths, applies the cap, samples, and stops cleanly on SIGTERM',
      fn: async function runsAndStops() {
        /**
         Disposable host the watcher is pointed at.
         */
        await using host = await makeHost({ threads: String(CAP_THREADS,), cpuPressure: 0, },);
        const { root, paths, } = host;
        /**
         The watcher process with every path overridden to the fixture.
         */
        const child = spawn(process.execPath, [WATCHER,], {
          env: {
            ...process.env,
            CPU_WATCH_CAP_FILE: paths.capFile,
            CPU_WATCH_CGROUP_FILE: paths.cgroupFile,
            CPU_WATCH_IO_WEIGHT_FILE: paths.ioWeightFile,
            CPU_WATCH_IO_BFQ_WEIGHT_FILE: paths.ioBfqWeightFile,
            CPU_WATCH_HWMON_ROOT: paths.hwmonRoot,
            CPU_WATCH_PROC_ROOT: paths.procRoot,
            CPU_WATCH_SAMPLE_DIR: paths.sampleDir,
          },
          stdio: ['ignore', 'pipe', 'pipe',],
        },);
        /**
         Everything the watcher printed, in arrival order.
         */
        const output: string[] = [];
        child.stdout.on('data', function collectOut(chunk: Buffer,): void {
          output.push(chunk.toString(),);
        },);
        child.stderr.on('data', function collectErr(chunk: Buffer,): void {
          output.push(chunk.toString(),);
        },);
        await wait(RUN_MS,);
        child.kill('SIGTERM',);
        const exit: readonly unknown[] = await once(child, 'exit',);
        expect(exit[0],).toBe(0,);
        /**
         All output joined for substring checks.
         */
        const text = output.join('',);
        expect(text,).toContain('WATCHER-STARTED',);
        expect(text,).toContain('CAP-APPLIED',);
        expect(text,).toContain('IO-WEIGHT-APPLIED',);
        expect(text,).toContain('WATCHER-STOPPED',);
        expect(await readFile(join(root, 'cgroup', TOOL_CGROUP_LEAF, 'cpu.max',), 'utf8',),).toBe(`${CAP_THREADS * PERIOD_USEC} ${PERIOD_USEC}`,);
        // Both weight files of the fixture were written; the live cgroup is never touched by this test.
        expect(await readFile(paths.ioBfqWeightFile, 'utf8',),).toBe(`default ${DEFAULT_IO_WEIGHT}`,);
        expect(await readFile(paths.ioWeightFile, 'utf8',),).toBe(`default ${DEFAULT_IO_WEIGHT}`,);
      },
    },),
  ],
},);
