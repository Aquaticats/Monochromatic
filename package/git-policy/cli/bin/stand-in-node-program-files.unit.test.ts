/**
 Holds what `writeStandInNodePrograms` decides: the folder it writes a stand-in program in names that program's own module
 type, so the program runs as CommonJS wherever a fixture puts it.

 What:  the program is written twice into a folder inside this package, which is the place a check's own home sits
        (`target/…`, under `package/git-policy/cli/package.json`'s `"type": "module"`), and each copy is started as a person
        starts it, by its own path:
        once through {@link writeStandInNodePrograms}, which writes the folder's `package.json` beside it, and once with
        nothing but `writeFile`, which leaves the module type to the package above it.

 Why:   a stand-in program whose body calls `require` is a CommonJS program, and Node reads a file with no extension by the
        module type of the nearest `package.json` above it. A fixture written without one beside it therefore inherits the
        type of whatever package it landed in, and a check of this package hands its children a home inside the package:
        on 2026-12-06 that made every stand-in `mvm` of the gate's `test.unit` die at its third line on the rented machine
        (`ReferenceError: require is not defined in ES module scope`), which failed ten cases of two files
        (`doc/the-ten-unit-cases-the-rented-machine-failed-2026-12-06.md`, and the run this file was written from).

 Why both arms: a reading that only ever saw the passing arm could pass on a folder that happens to sit outside every
        package, which is exactly how this defect hid for a day: this workstation's session carries
        `NODE_OPTIONS=--permission-audit`, and Node loads such a program as CommonJS when the permission audit is asked for.
        So each child is given an environment with `NODE_OPTIONS` taken out, and the arm written without the module type
        is the positive control: it must fail, and with the module error, or the passing arm proves nothing.

 The error the second arm reads is `/usr/bin/node` 26.14.0's own text for that failure, captured on 2026-12-06 on this
 workstation and on the rented machine, both of which printed it word for word.
 */
import {
  mkdir,
  mkdtempDisposable,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  environmentAFixtureChildMayInherit,
} from '../bin/fixture-git-environment-for-tests.ts';
import { runGateCommand, } from '../bin/native-gate-run.ts';
import { writeStandInNodePrograms, } from '@monochromatic-dev/test-harness-core/ts/stand-in-node-program-files-for-tests.ts';

//region The program both arms write

/**
 The body both arms write: a CommonJS program that answers one line, and one line only.

 It calls `require` on a built-in module, because that call is what says which module type Node read the file as: an ES
 module has no `require`, and Node refuses it by name.
 */
const THE_PROGRAM_BOTH_ARMS_WRITE = `
const { writeSync } = require('node:fs')
writeSync(1, 'the stand-in answered' + String.fromCharCode(10))
`;

/**
 The line the program answers, which is what a run that read it as CommonJS prints.
 */
const THE_LINE_THE_PROGRAM_ANSWERS = 'the stand-in answered\n';

/**
 The words `/usr/bin/node` 26.14.0 printed for a program it read as a module and whose body called `require`, copied from
 the capture named in this file's own doc.

 Only the first line stands here: the frames that follow it name a fixture folder, which changes with every run.
 */
const THE_MODULE_REFUSAL_LINE = 'ReferenceError: require is not defined in ES module scope, you can use import instead';

/**
 Milliseconds one written program may run before the runner stops it.

 The program writes one line and ends: a minute is far past what that costs, and a program still running then is one this
 control has to stop rather than wait for.
 */
const ONE_PROGRAM_MILLISECONDS = 60_000;

//endregion The program both arms write

//region The folder the arms write into, and the run of one program there

/**
 The folder both arms write into, which is inside this package and so under its `"type": "module"` package file.

 It is made under `target/`, beside the folders a check's own home is made in
 (`bin/the-home-a-check-gives-its-children-for-tests.ts`), because that is the place the defect was met: a fixture folder a
 package's own type reaches.

 `target/` is a build folder a checkout may hold none of, and `mkdtemp` makes the last part of its own path and nothing
 above it, so this control makes its own folder first.
 */
const THE_FOLDER_THE_ARMS_WRITE_INTO = join(
  import.meta.dirname,
  '..',
  'target',
  'stand-in-node-program-files',
);

await mkdir(
  THE_FOLDER_THE_ARMS_WRITE_INTO,
  { recursive: true, },
);

/**
 What one written program answered.
 */
type TheRunOfOneProgram = {
  /**
   The status the program exited with.
   */
  readonly status: number;
  /**
   Everything it wrote on standard output.
   */
  readonly stdout: string;
  /**
   Everything it wrote on standard error.
   */
  readonly stderr: string;
};

/**
 Start one written program by its own path, with the variable that hid this defect taken out of its environment.

 `NODE_OPTIONS` is removed rather than set to a value of this control's choosing: a value would be one more thing this
 reading depends on, and what the arm needs is Node's own default answer for the folder.

 @param program - the program's path, which its own first line makes executable

 @returns what it printed and the status it ended with

 @example
 ```ts
 const run = await runOneWrittenProgram({ program: join(folder, 'stand-in') });
 ```
 */
async function runOneWrittenProgram({ program, }: { readonly program: string; },): Promise<TheRunOfOneProgram> {
  /**
   The environment the program is given: a fixture child's own, without the variable this workstation's session sets.
   */
  const environment: NodeJS.ProcessEnv = environmentAFixtureChildMayInherit();
  delete environment.NODE_OPTIONS;
  /**
   What the program answered, read by the gate commands' own bounded runner.
   */
  const outcome = await runGateCommand({
    program,
    args: [],
    deadlineMilliseconds: ONE_PROGRAM_MILLISECONDS,
    environment,
    workingDirectory: import.meta.dirname,
  },);
  return {
    status: outcome.status,
    stdout: outcome.stdout,
    stderr: outcome.stderr,
  };
}

//endregion The folder the arms write into, and the run of one program there

await describe({
  name: '',
  children: [
    //region The folder's own module type

    describe({
      name: writeStandInNodePrograms.name,
      children: [
        it({
          name: 'writes a program its folder reads as CommonJS, inside a package that names another type',
          fn: async () => {
            await using work = await mkdtempDisposable(join(
              THE_FOLDER_THE_ARMS_WRITE_INTO,
              'with-its-own-package-',
            ),);
            /**
             The folder the program is written in, which goes first on a child's `PATH` where a fixture puts it.
             */
            const folder = join(
              work.path,
              'path',
            );
            await writeStandInNodePrograms({
              folder,
              programs: { 'stand-in': THE_PROGRAM_BOTH_ARMS_WRITE },
            },);
            /**
             What the program answered when it was started as a fixture's child starts it.
             */
            const run = await runOneWrittenProgram({ program: join(
              folder,
              'stand-in',
            ), },);
            expect(run.status,).toBe(0,);
            expect(run.stdout,).toBe(THE_LINE_THE_PROGRAM_ANSWERS,);
            expect(run.stderr,).toBe('',);
          },
        },),
        it({
          name: 'shows the reading can see the module type: the same program written with no package of its own is read as a module',
          fn: async () => {
            await using work = await mkdtempDisposable(join(
              THE_FOLDER_THE_ARMS_WRITE_INTO,
              'with-no-package-of-its-own-',
            ),);
            /**
             The folder the program is written in, which no `package.json` of this control's is written into.
             */
            const folder = join(
              work.path,
              'path',
            );
            await mkdir(
              folder,
              { recursive: true, },
            );
            await writeFile(
              join(
                folder,
                'stand-in',
              ),
              // The first line a program needs to be started by its path, and the body both arms write: no
              // `package.json` stands beside it, which is the state a fixture was in when the gate failed.
              `#!${process.execPath}\n${THE_PROGRAM_BOTH_ARMS_WRITE}`,
              { mode: 0o700, },
            );
            /**
             What this program answered when it was started the same way.
             */
            const run = await runOneWrittenProgram({ program: join(
              folder,
              'stand-in',
            ), },);
            expect(run.status,).toBe(1,);
            expect(run.stdout,).toBe('',);
            expect(run.stderr,).toContain(THE_MODULE_REFUSAL_LINE,);
          },
        },),
      ],
    },),

    //endregion The folder's own module type
  ],
},);
