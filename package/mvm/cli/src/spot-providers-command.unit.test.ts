/**
 Controls for the `spot-providers` command: each provider with a log line is
 printed once with its good or naughty verdict, its counts over the last day and
 over all lines, and its last taken-away moment and naughty window; an empty log
 prints one sentence.

 @module
 */

import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { MS_PER_DAY, MS_PER_HOUR, } from '@monochromatic-dev/const-core/ts';
import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';

import { SPOT_MACHINE_LOG_FILE_NAME, SPOT_MACHINE_LOG_OLDER_FILE_NAME, } from '../dist/final/node/index.mjs';
import {
  createSandbox,
  runCli,
} from './fixture.cli-harness.ts';
import { it, } from './fixture.test-limits.ts';

/**
 Seconds-scale fixture moments are taken from this run's clock so the verdict is
 decided by the test's own arrangement, not by when the suite runs.
 */
await describe({
  name: 'spot-providers command',
  children: [
    it({
      name: 'prints each provider from a made-up log with its verdict, counts and naughty window without a backend or a program start',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const logDir = join(
          sandbox.home,
          'spot-log',
        );
        const emptyPath = join(
          sandbox.home,
          'empty-path',
        );
        await mkdir(
          logDir,
          { recursive: true, },
        );
        await mkdir(emptyPath,);
        const now = Date.now();
        const recentTakenAt = new Date(now - (MS_PER_HOUR / 2),).toISOString();
        const keptTodayAt = new Date(now - (3 * MS_PER_HOUR),).toISOString();
        const olderAt = new Date(now - (2 * MS_PER_DAY),).toISOString();
        await writeFile(
          join(
            logDir,
            SPOT_MACHINE_LOG_OLDER_FILE_NAME,
          ),
          [
            JSON.stringify({ endedAt: olderAt, end: 'kept', provider: 'beam', readyAt: olderAt, },),
            JSON.stringify({ endedAt: olderAt, end: 'taken-away', provider: 'beam', readyAt: olderAt, reason: 'spot-taken-back', },),
            JSON.stringify({ endedAt: olderAt, end: 'kept', provider: 'gcloud', readyAt: olderAt, },),
            JSON.stringify({ endedAt: olderAt, end: 'taken-away', provider: 'aws', readyAt: olderAt, reason: 'spot-taken-back', },),
            '',
          ].join('\n',),
        );
        await writeFile(
          join(
            logDir,
            SPOT_MACHINE_LOG_FILE_NAME,
          ),
          [
            JSON.stringify({ endedAt: recentTakenAt, end: 'taken-away', provider: 'beam', readyAt: keptTodayAt, reason: 'spot-taken-back', },),
            JSON.stringify({ endedAt: keptTodayAt, end: 'kept', provider: 'beam', readyAt: keptTodayAt, },),
            JSON.stringify({ endedAt: keptTodayAt, end: 'kept', provider: 'aws', readyAt: keptTodayAt, },),
            '{"provider":"beam",',
            JSON.stringify({ nonsense: true, },),
            '',
          ].join('\n',),
        );
        const result = await runCli({
          args: ['spot-providers',],
          backendWords: [],
          env: {
            MVM_SPOT_MACHINE_LOG_DIR: logDir,
            PATH: emptyPath,
          },
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stderr,).toBe('',);
        expect(result.stdout,).toBe([
          `aws: good; last day 1 kept, 0 taken away; all lines 1 kept, 1 taken away; last taken away ${olderAt}, naughty until ${new Date(Date.parse(olderAt,) + MS_PER_HOUR,).toISOString()}`,
          `beam: naughty; last day 1 kept, 1 taken away; all lines 2 kept, 2 taken away; last taken away ${recentTakenAt}, naughty until ${new Date(Date.parse(recentTakenAt,) + MS_PER_HOUR,).toISOString()}`,
          'gcloud: good; last day 0 kept, 0 taken away; all lines 1 kept, 0 taken away; no machine taken away',
          '',
        ].join('\n',),);
      },
    },),
    it({
      name: 'prints one sentence and exits 0 when the log is empty',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const result = await runCli({
          args: ['spot-providers',],
          backendWords: [],
          env: {
            MVM_SPOT_MACHINE_LOG_DIR: join(
              sandbox.home,
              'no-log-here',
            ),
          },
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stderr,).toBe('',);
        expect(result.stdout,).toBe('no spot provider is in the spot-machine log yet\n',);
      },
    },),
  ],
},);
