/**
 What the two places of this package that hand `systemd-run` a command pass it: the transfer scope the runner starts, and
 the root and user scopes the printed stage commands carry.

 The transfer control starts the runner's own program resolution, with a stand-in `systemd-run` first on the search path
 that records the argument vector it was given, so what it reads is exactly what a manager would read. The stage
 control reads the scope words the configuration builds.

 @module
 */

import {
  chmod,
  mkdir,
  mkdtemp,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  createGuidedConfig,
  createRunner,
  parseMoveOptions,
  startDeadlineClock,
} from '../dist/final/node/index.mjs';

/**
 The argument that turns `systemd-run`'s own expansion of `${NAME}`, a whole `$NAME` and `$$` off.
 */
const expansionSwitch = '--expand-environment=no';

/**
 The three forms `systemd-run` reads as a grammar of its own, each one whole argument of the command it is given.
 */
const GRAMMAR_FORMS = [
  ['$', '{NAME}',].join('',),
  '$NAME',
  '$$',
];

/**
 The mode the stand-in program is written with: readable and executable by its owner, and by no one else.
 */
const STAND_IN_MODE = 0o755;

/**
 Puts a folder first on this process's search path.

 @param bin - the folder to put first

 @returns the value that puts the previous search path back

 @example
 ```ts
 const searchPath = firstOnPath(bin);
 searchPath.putBack();
 ```
 */
function firstOnPath(bin: string,): {
  readonly putBack: () => void;
  readonly [Symbol.dispose]: () => void;
} {
  const previous = process.env.PATH;
  process.env.PATH = `${bin}:${previous ?? ''}`;
  /**
   Restores the previous search path.
   */
  function putBack(): void {
    if (previous === undefined) delete process.env.PATH;
    else process.env.PATH = previous;
  }
  return {
    putBack,
    [Symbol.dispose]: putBack,
  };
}

/**
 Writes a stand-in `systemd-run` that records every argument it is given, one per line, and starts nothing.

 The recorded argument never holds a newline in these controls, so one line per argument is the whole vector.

 @param recordFile - file the stand-in writes its argument vector to

 @returns the program text, without the leading interpreter line

 @example
 ```ts
 await writeFile(join(bin, 'systemd-run'), standInText({ recordFile: '/s/recorded.txt' }));
 ```
 */
function standInText({ recordFile, }: { readonly recordFile: string },): string {
  return [
    '#!/usr/bin/env bash',
    `for argument in "$@"; do printf '%s\\n' "$argument"; done > "${recordFile}"`,
    '',
  ].join('\n',);
}

await describe({
  name: '',
  children: [
    describe({
      name: createRunner.name,
      children: [
        it({
          name: 'hands a braced name, a whole bare name and a double dollar to a transfer unchanged, with the expansion switched off in front of them',
          fn: async () => {
            /**
             The folder this control writes its stand-in and its record into.
             */
            const scratch = await mkdtemp(join(scratchRoot(), 'transfer-scope-',),);
            /**
             The folder the stand-in `systemd-run` is found in.
             */
            const bin = join(scratch, 'bin',);
            await mkdir(bin,);
            /**
             The file the stand-in writes the argument vector it was given to.
             */
            const recordFile = join(scratch, 'recorded-arguments.txt',);
            /**
             The stand-in program.
             */
            const program = join(bin, 'systemd-run',);
            await writeFile(program, standInText({ recordFile, },),);
            await chmod(program, STAND_IN_MODE,);
            /**
             A first pass that runs, so the runner starts what it is asked to start.
             */
            const options = parseMoveOptions([
              '--pass=first',
              `--main=${join(scratch, 'main',)}`,
              `--snapshots=${join(scratch, 'snapshots',)}`,
              `--received=${join(scratch, 'received',)}`,
              `--final=${join(scratch, 'final',)}`,
              `--state=${join(scratch, 'state',)}`,
              '--run',
            ],);
            /**
             The runner of this invocation, as the copy tool builds it.
             */
            const runner = createRunner({
              options,
              clock: startDeadlineClock({ totalSeconds: options.totalDeadlineSeconds, },),
            },);
            {
              using searchPath = firstOnPath(bin,);
              await runner.exec({
                command: '/bin/printf',
                args: GRAMMAR_FORMS,
                transfer: true,
              },);
            }
            /**
             Every argument the stand-in was given, in the order it was given.
             */
            const recorded = (await readFile(recordFile, 'utf8',)).split('\n',).slice(0, -1,);
            /**
             Where the transfer's own program starts in that vector.
             */
            const programAt = recorded.indexOf('/bin/printf',);
            expect(programAt,).toBeGreaterThan(0,);
            expect(recorded,).toContain(expansionSwitch,);
            expect(recorded.indexOf(expansionSwitch,),).toBeLessThan(programAt,);
            expect(recorded.slice(programAt,),).toEqual(['/bin/printf', ...GRAMMAR_FORMS,],);
          },
        },),
      ],
    }),
    describe({
      name: createGuidedConfig.name,
      children: [
        it({
          name: 'gives the root and user scopes of every stage command the switch that keeps the manager from reading a dollar in a path they carry',
          fn: async () => {
            /**
             A disposable home the configuration is built against.
             */
            const home = await mkdtemp(join(scratchRoot(), 'guided-config-home-',),);
            const config = await createGuidedConfig({
              env: { HOME: home, },
              nodePath: process.execPath,
            },);
            expect(config.userScope,).toContain(expansionSwitch,);
            expect(config.rootScope,).toContain(expansionSwitch,);
          },
        },),
      ],
    }),
  ],
},);
