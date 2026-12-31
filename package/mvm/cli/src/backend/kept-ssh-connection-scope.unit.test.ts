/**
 The scope words a kept connection's opener is started with, against a
 stand-in `systemd-run`. No user manager and no real scope is reached.
 */

import {
  chmod,
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import { ownScopeWords, } from '../../dist/final/node/index.mjs';

/**
 Writes a stand-in `systemd-run` in a folder and names the folder for `PATH`.

 @param folder - folder the stand-in's `bin` folder is made in

 @param body - shell script text after the logging line

 @param log - file the script appends its arguments to

 @returns the `PATH` value and the program path
 */
async function writeScopeMaker({
  folder,
  body,
  log,
}: {
  readonly body: string;
  readonly folder: string;
  readonly log: string;
},): Promise<{
  readonly path: string;
  readonly program: string
}> {
  const bin = join(folder, 'bin',);
  await mkdir(bin, { recursive: true, },);
  const program = join(bin, 'systemd-run',);
  await writeFile(
    program,
    `#!/bin/sh\nprintf '%s\\n' "$@" >> ${JSON.stringify(log,)}\n${body}\n`,
  );
  await chmod(program, 0o700,);
  return {
    path: bin,
    program,
  };
}

await describe({
  name: 'kept ssh connection scope',
  children: [
    it({
      name: 'names the scope for what it holds and puts the command after its words',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'mvm-scope-', },);
        const log = join(folder.path, 'calls',);
        const { path, } = await writeScopeMaker({
          body: 'exit 0',
          folder: folder.path,
          log,
        },);
        const words = await ownScopeWords({
          environment: { PATH: path, },
          unitPrefix: 'mvm-host-ssh',
        },);
        expect(words[0],).toBe('systemd-run',);
        expect(words,).toContain('--user',);
        expect(words,).toContain('--scope',);
        expect(words,).toContain('--expand-environment=no',);
        expect(words.join(' '),).toContain('--unit=mvm-host-ssh-',);
        expect(words.at(-1,),).toBe('--',);
        expect(await readFile(log, 'utf8',),).toContain('--scope',);
      },
    },),
    it({
      name: 'asks the scope question once in a process however many calls follow',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'mvm-scope-once-', },);
        const log = join(folder.path, 'calls',);
        const { path, } = await writeScopeMaker({
          body: 'exit 0',
          folder: folder.path,
          log,
        },);
        /**
         The same question each time, as calls of one process ask it.
         */
        const question = {
          environment: { PATH: path, },
          unitPrefix: 'mvm-host-ssh',
        };
        expect(await ownScopeWords(question,),).toContain('--scope',);
        expect(await ownScopeWords(question,),).toContain('--scope',);
        /**
         Answers of calls that ask side by side.
         */
        const [left, right,] = await Promise.all([
          ownScopeWords(question,),
          ownScopeWords(question,),
        ],);
        expect(left,).toContain('--scope',);
        expect(right,).toContain('--scope',);
        const lines = (await readFile(log, 'utf8',))
          .split('\n',);
        expect(lines.filter(function scopeWord(line,) {
          return line === '--scope';
        },),).toHaveLength(1,);
      },
    },),
    it({
      name: 'returns no words when systemd-run refuses the scope',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'mvm-scope-refused-', },);
        const log = join(folder.path, 'calls',);
        const { path, } = await writeScopeMaker({
          body: 'exit 1',
          folder: folder.path,
          log,
        },);
        expect(await ownScopeWords({
          environment: { PATH: path, },
          unitPrefix: 'mvm-host-ssh',
        },),).toEqual([],);
      },
    },),
    it({
      name: 'asks again after a no, so a user manager that was only busy gives scopes later',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'mvm-scope-busy-', },);
        const log = join(folder.path, 'calls',);
        /**
         File the stand-in leaves at its first call, which it refuses.
         */
        const asked = JSON.stringify(join(folder.path, 'asked',),);
        const { path, } = await writeScopeMaker({
          body: `[ -e ${asked} ] && exit 0
: > ${asked}
exit 1`,
          folder: folder.path,
          log,
        },);
        /**
         The same question each time, as calls of one process ask it.
         */
        const question = {
          environment: { PATH: path, },
          unitPrefix: 'mvm-host-ssh',
        };
        expect(await ownScopeWords(question,),).toEqual([],);
        expect(await ownScopeWords(question,),).toContain('--scope',);
      },
    },),
  ],
},);
