/** Temporary: says which program reads the stop hook's bundle a second time on a runner, then is removed. @module */

import {
  commandTheManifestRuns,
  makeHookFixture,
  pluginHookEnvironment,
} from '@monochromatic-dev/claude-code-plugin-source/running-committed-hooks-in-tests';
import { describe, expect, it, } from '@monochromatic-dev/test-harness-core';
import { execFileSync, spawnSync, } from 'node:child_process';
import { readFileSync, readlinkSync, } from 'node:fs';
import { join, resolve, } from 'node:path';

import { offlineJudgeIn, stopped, } from './stopped-turn.test-fixture.ts';

const PLUGIN_ROOT = resolve(import.meta.dirname, '..',);

await describe({
  name: 'probe of the bundle reads',
  concurrency: 1,
  children: [
    it({
      name: 'prints every call that touches the bundle',
      fn: async () => {
        await using fixture = await makeHookFixture();
        const environment = await offlineJudgeIn(fixture,);
        const event = await stopped(fixture,);
        const command = await commandTheManifestRuns({ pluginRoot: PLUGIN_ROOT, event, },);
        const env = { ...fixture.environment, ...pluginHookEnvironment({ fixture, pluginRoot: PLUGIN_ROOT, extraEnvironment: environment, },), };
        const trace = join(fixture.workFolder, 'trace',);
        spawnSync('strace', ['-f', '-y', '-qq', '-s', '40', '-e', 'trace=execve,openat,read,pread64,close', '-o', trace, '/bin/sh', '-c', command,], { input: JSON.stringify(event,), env, cwd: fixture.workFolder, },);
        const lines = readFileSync(trace, 'utf8',).split('\n',)
          .filter(line => line.includes('execve(',) || line.includes('bundle/node/index.mjs',));
        process.stdout.write(`PROBE sh: ${readlinkSync('/bin/sh',)}\nPROBE env: ${execFileSync('/usr/bin/env', ['--version',],).toString().split('\n',)[0]}\n${lines.map(line => `PROBE ${line.slice(0, 260,)}`,).join('\n',)}\n`,);
        expect(lines.length,).toBeGreaterThan(0,);
      },
      timeout: 300_000,
    },),
  ],
},);
