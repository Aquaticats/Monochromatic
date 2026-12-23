/**
 The one way this package's fixtures write a stand-in Node program: the program's own words, and the module type its
 folder is read as, written beside it.

 What:  `writeStandInNodePrograms` makes one folder, writes the folder's own `package.json` naming the CommonJS module
        type, and then writes each stand-in program under the name a `PATH` lookup asks for, with a first line naming the
        running Node by its own path and no shebang a lookup would have to answer.
 Why:   Node reads a file whose name carries no extension by the module type of the nearest `package.json` above it
        (`node --experimental-...` off, which is how the rented machine's Node runs): with none beside it, the answer is
        the type of any package above the fixture. A check of this package hands its children a home inside this package
        (`bin/the-home-a-check-gives-its-children-for-tests.ts`, `target/check-homes/…`), and this package's own
        `package.json` names `"type": "module"` (`package/git-policy/cli/package.json:5`), so a stand-in program written
        without a `package.json` of its own was read as an ES module and died at its third line with
        `ReferenceError: require is not defined in ES module scope`, which is what failed ten cases of `test.unit` on the
        gate after `0.6.1-alpha.63` (`doc/the-ten-unit-cases-the-rented-machine-failed-2026-12-06.md`).
        This workstation hid it, because the session there carries `NODE_OPTIONS=--permission-audit`, and Node loads such
        a program as CommonJS when it is asked for the permission audit; the same fixtures fail here with
        `NODE_OPTIONS` unset (measured 2026-12-06).
 Why the folder's own `package.json`: the nearest `package.json` decides, so the stand-in's type is a fact the fixture
        states rather than one an enclosing package happens to hold. A fixture folder may sit anywhere, including under a
        round's `target/`, and nothing a fixture writes may depend on that.
 Why one module: every fixture that writes a stand-in program wrote its own `writeFile` call and left the module type to
        the folder it landed in, so every one of them held the same defect. The programs are one shape, so one call writes
        them, and a fixture written beside these is right the day it lands.

 The programs themselves are still each fixture's own text: this module writes the file, the shebang and the folder's
 module type, and knows nothing of what a stand-in answers.
 */
import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

/**
 The module type every stand-in program of this package is read as.

 CommonJS, because each program's body uses `require`: the programs are the shortest Node program that records or answers
 something, and none of them has a module of its own to import.
 */
const STAND_IN_MODULE_TYPE = 'commonjs';

/**
 The name of the file that names a folder's module type to Node.
 */
const PACKAGE_JSON_NAME = 'package.json';

/**
 The text of the folder's own `package.json`: one field, so the stand-in's type is not left to an enclosing package.

 It is written every time, because it says one thing and a fixture folder is fresh: a file rewritten with the same bytes
 costs one write and no branch.
 */
const PACKAGE_JSON_TEXT = `{"type":"${STAND_IN_MODULE_TYPE}"}\n`;

/**
 The permission bits every stand-in program is given: the owner alone runs it, as every other fixture program of this
 package is.
 */
const PROGRAM_MODE = 0o700;

/**
 The first line of every stand-in program, which names the running Node by its own path.

 A `/usr/bin/env node` line would find whatever a `PATH` holds first, and a fixture's `PATH` holds stand-ins first: the
 stand-in `node` some checks start would then run the program instead of Node.
 */
const SHEBANG_LINE = `#!${process.execPath}\n`;

/**
 Wrap one stand-in program so the process ends when its parent goes, through the pipe at its standard input.

 A stand-in started by a driver's step command has a pipe at standard input whose writing end the driver holds open
 (in the Git wrapper, `run_step_command` of `package/git-policy/cli.container-tests/src/guest_execution_step_commands.rs`).
 The stand-in reads that pipe; when the driver is killed, the kernel closes its writing end and the read reports the end,
 so the process exits without a signal and without a time limit. The program exits by itself once its own work is done,
 so the open pipe never keeps a stand-in alive while its parent waits for it.

 @param program - the stand-in program's own body, which may use `await` as an async function's body does

 @returns the whole program, which exits with its own `process.exitCode` once its body finishes

 @example
 ```ts
 const program = aStandInProgramThatEndsWithItsParent({ program: `process.stdout.write('ok\\n')` });
 ```
 */
export function aStandInProgramThatEndsWithItsParent({ program }: { readonly program: string; },): string {
  return `const parentPipe = process.stdin
const parentEnded = function parentEnded() { process.exit(0) }
parentPipe.on('end', parentEnded)
parentPipe.on('error', parentEnded)
parentPipe.resume()
;(async function standInBody() {
${program}
})().then(function bodyEnded() { process.exit(process.exitCode ?? 0) }, function bodyFailed(error) { throw error })
`;
}

/**
 Write one folder of stand-in Node programs, with the folder's own CommonJS module type.

 @param folder - the folder the programs are written in, which is put first on the `PATH` of every child meant to reach
   them; the folder's own `package.json` is written here

 @param programs - one entry per program, the name a `PATH` lookup asks for and the program's body without a shebang

 Every file is written before this answers, so a caller may start a child on the folder as its next line.

 @example
 ```ts
 // The stand-in `mvm` and the stand-in `node` of one fixture, in the folder that goes first on a child's PATH
 await writeStandInNodePrograms({ folder: programs, programs: { mvm: standInMvmProgram, node: standInNodeProgram } });
 ```
 */
export async function writeStandInNodePrograms({
  folder,
  programs,
}: {
  readonly folder: string;
  readonly programs: Readonly<Record<string, string>>;
},): Promise<void> {
  await mkdir(
    folder,
    { recursive: true, },
  );
  await writeFile(
    join(
      folder,
      PACKAGE_JSON_NAME,
    ),
    PACKAGE_JSON_TEXT,
  );
  /**
   Every program written beside the folder's package file, each under the name a `PATH` lookup asks for.
   */
  await Promise.all(
    Object.keys(programs,)
      .map(function oneWrite(name: string,): Promise<void> {
        return writeFile(
          join(
            folder,
            name,
          ),
          SHEBANG_LINE + programs[name],
          { mode: PROGRAM_MODE, },
        );
      },),
  );
}
