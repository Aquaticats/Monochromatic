/**
 The scope words a kept connection's opener is started with, against a
 stand-in `systemd-run`. No user manager and no real scope is reached.
 */

import {
  spawn,
} from 'node:child_process';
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
  pathToFileURL,
} from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import { ownScopeWords, } from '../../dist/final/node/index.mjs';

/**
 Built package entry the child processes import.
 */
const BUILT_ENTRY = pathToFileURL(join(
  import.meta.dirname,
  '..',
  '..',
  'dist',
  'final',
  'node',
  'index.mjs',
),).href;

/**
 Runs one Node process that asks the scope question with its environment.

 @param environment - variables the child process reads

 @returns exit status of the child process

 @example
 ```ts
 await runScopeAskingProcess({ environment: { PATH: '/bin', XDG_RUNTIME_DIR: '/run/user/1' } });
 ```
 */
function runScopeAskingProcess({
  environment,
}: {
  readonly environment: Readonly<NodeJS.ProcessEnv>;
},): Promise<number> {
  /**
   Program text the child process runs.
   */
  const source = `import { ownScopeWords, } from ${JSON.stringify(BUILT_ENTRY,)};
const words = await ownScopeWords({ environment: process.env, unitPrefix: 'mvm-host-ssh', },);
if (!words.includes('--scope',)) process.exit(1);`;
  return new Promise<number>(function track(resolve, reject,) {
    /**
     Child process asking the question.
     */
    const child = spawn(
      process.execPath,
      [
        '--input-type=module',
        '--eval',
        source,
      ],
      {
        env: environment,
        stdio: 'ignore',
      },
    );
    child.once('error', reject,);
    child.once(
      'exit',
      function ended(code: unknown,) {
        resolve((typeof code) === 'number' ? code : 1,);
      },
    );
  },);
}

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
          environment: {
            PATH: path,
            XDG_RUNTIME_DIR: folder.path,
          },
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
          environment: {
            PATH: path,
            XDG_RUNTIME_DIR: folder.path,
          },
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
          environment: {
            PATH: path,
            XDG_RUNTIME_DIR: folder.path,
          },
          unitPrefix: 'mvm-host-ssh',
        },),).toEqual([],);
      },
    },),
    it({
      name: 'asks the scope question once across processes that follow one another',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'mvm-scope-processes-', },);
        const log = join(folder.path, 'calls',);
        const { path, } = await writeScopeMaker({
          body: 'exit 0',
          folder: folder.path,
          log,
        },);
        const environment = {
          ...process.env,
          PATH: path,
          XDG_RUNTIME_DIR: folder.path,
        };
        expect(await runScopeAskingProcess({ environment, },),).toBe(0,);
        expect(await runScopeAskingProcess({ environment, },),).toBe(0,);
        const lines = (await readFile(log, 'utf8',))
          .split('\n',);
        expect(lines.filter(function scopeWord(line,) {
          return line === '--scope';
        },),).toHaveLength(1,);
      },
      timeout: 30_000,
    },),
  ],
},);
