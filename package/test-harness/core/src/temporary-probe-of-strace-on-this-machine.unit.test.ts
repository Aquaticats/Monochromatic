/** Temporary: says whether strace may follow a program on this machine, then is removed. @module */

import { execFile, } from 'node:child_process';
import {
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { promisify, } from 'node:util';

import { describe, expect, it, } from '@monochromatic-dev/test-harness-core';

import { usingTempDirectory, } from './scratch-root.ts';

const run = promisify(execFile,);

await describe({
  name: 'probe of strace',
  concurrency: 1,
  children: [
    it({
      name: 'follows a node child and sees its file calls',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'strace-probe-', },);
        const trace = join(folder.path, 'trace',);
        const read = join(folder.path, 'read-me',);
        await writeFile(read, 'x'.repeat(100,),);
        const version = await run('strace', ['--version',],);
        const scope = await readFile('/proc/sys/kernel/yama/ptrace_scope', 'utf8',).catch(String,);
        const script = `const fs = require('node:fs'); const { execFileSync } = require('node:child_process');
          fs.promises.readFile(${JSON.stringify(read,)}).then(() => execFileSync('true'));`;
        const calls = 'execve,openat,openat2,statx,newfstatat,fstat,read,pread64,fsync,fdatasync,io_uring_setup';
        const traced = await run(
          'strace',
          ['-f', '-y', '-qq', '-s', '0', '-e', `trace=${calls}`, '-o', trace, process.execPath, '--eval', script,],
          { env: { PATH: '/usr/bin:/bin', UV_USE_IO_URING: '0', }, },
        ).then(() => 'ran', (error: unknown) => String(error,),);
        const lines = (await readFile(trace, 'utf8',).catch(String,)).split('\n',);
        const mine = lines.filter(line => line.includes('read-me',));
        process.stdout.write(`PROBE strace: ${version.stdout.split('\n',)[0]}\nPROBE yama scope: ${scope.trim()}\n`
          + `PROBE traced: ${traced}\nPROBE lines: ${String(lines.length,)}\n`
          + `PROBE execve: ${String(lines.filter(line => line.includes('execve(',) && line.endsWith('= 0',)).length,)}\n`
          + `PROBE io_uring_setup: ${String(lines.filter(line => line.includes('io_uring_setup',)).length,)}\n`
          + `PROBE sqpoll rings: ${String(lines.filter(line => line.includes('IORING_SETUP_SQPOLL|',) || line.includes('flags=IORING_SETUP_SQPOLL',),).length,)}\n`
          + `PROBE node: ${process.version} libuv ${process.versions.uv}\n`
          + `PROBE calls on the file:\n${mine.map(line => `PROBE   ${line}`,).join('\n',)}\n`,);
        expect(mine.length,).toBeGreaterThan(0,);
      },
    },),
  ],
},);
