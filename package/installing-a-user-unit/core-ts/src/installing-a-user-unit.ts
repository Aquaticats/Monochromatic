/**
 The parts every program that installs a user unit of this repository shares: rendering an at-sign template, the folder an
 account's units live in, the interpreter a unit names, the check that a checkout is the main one whose path may stand in a unit,
 and the write that leaves an unchanged file untouched.

 `@monochromatic-dev/installing-a-user-unit-core-ts` holds these beside the manager commands, so the programs that install the Pi
 rebuild units and the Claude Code hooks service use one copy of each.

 @module
 */

import {
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  join,
  resolve,
} from 'node:path';

import { errorCodeOf, } from '@monochromatic-dev/caught-value-core/ts';

import type {
  RunCommand,
} from './a-command-of-the-machine.ts';

//region Constants

/**
 The folder of an account's own units inside its home, which the units are written into and removed from.
 */
export const UNIT_FOLDER_PARTS: readonly string[] = [
  '.config',
  'systemd',
  'user',
];

/**
 The name of the interpreter the service runs the program with, as the installing `PATH` names it, never resolved through a link: a
 toolchain launcher keeps its name across a toolchain update, where the versioned program behind it does not.
 */
export const INTERPRETER_NAME = 'node';

//endregion Constants

//region Rendering one unit

/**
 Replaces every `@NAME@` placeholder of a unit template.

 @param template - the unit text, with placeholders

 @param values - placeholder name, without the at signs, to the text that replaces it

 @returns the rendered unit

 @throws Error when the at signs do not pair up or a placeholder has no value, so a unit is never installed half rendered

 @example
 ```ts
 renderUnit({ template: 'WorkingDirectory=@REPOSITORY@', values: { REPOSITORY: '/r', }, },); // 'WorkingDirectory=/r'
 ```
 */
export function renderUnit({
  template,
  values,
}: {
  readonly template: string;
  readonly values: Readonly<Record<string, string>>;
},): string {
  /**
   Text between at signs: even positions are plain text, odd positions are placeholder names.
   */
  const pieces = template.split('@',);
  if ((pieces.length % 2) === 0) {
    throw new Error('the unit template has an at sign that does not pair with another',);
  }
  return pieces.map(function substitute(
    piece,
    index,
  ) {
    if ((index % 2) === 0) {
      return piece;
    }
    /**
     What this placeholder stands for.
     */
    const value = values[piece];
    if (value === undefined) {
      throw new Error(`the unit template has a placeholder @${piece}@ with no value`,);
    }
    return value;
  },)
    .join('',);
}

/**
 Renders a unit template file with the values at the placeholders.

 @param path - the template file to read

 @param values - placeholder name, without the at signs, to the text that replaces it

 @returns the rendered unit

 @throws Error when the template cannot be read or rendered

 @example
 ```ts
 const unit = await renderedTemplateOf({ path: '/repo/systemd/x.service', values: { REPOSITORY: '/r', }, },);
 ```
 */
export async function renderedTemplateOf({
  path,
  values,
}: {
  readonly path: string;
  readonly values: Readonly<Record<string, string>>;
},): Promise<string> {
  return renderUnit({
    template: await readFile(
      path,
      'utf8',
    ),
    values,
  },);
}

/**
 The folder an account's own units live in, which the one path `--home` decides.

 `$XDG_CONFIG_HOME` is deliberately not read: a home given on the command line has to name every path the units land in, or a person
 installing into a home of their own would write into the one their environment names.

 @param home - the account's home folder

 @param unitDirectory - the folder named on the command line, when one was

 @returns the folder the units are written into

 @example
 ```ts
 unitFolderOf({ home: '~', },); // '~/.config/systemd/user'
 ```
 */
export function unitFolderOf({
  home,
  unitDirectory,
}: {
  readonly home: string;
  readonly unitDirectory?: string;
},): string {
  return unitDirectory ?? join(
    home,
    ...UNIT_FOLDER_PARTS,
  );
}

/**
 The path `PATH` names for a program, with no link resolved.

 @param found - what `which` answered for the program

 @param program - the program's name, which the refusal names

 @returns the path, which is the first line of the answer that holds anything

 @throws Error when the answer holds no path, since the service would then name an interpreter nothing runs

 @example
 ```ts
 pathNamedOnPath({ found: '/usr/bin/node\n', },); // '/usr/bin/node'
 ```
 */
export function pathNamedOnPath({
  found,
  program = INTERPRETER_NAME,
}: {
  readonly found: string;
  readonly program?: string;
},): string {
  /**
   The first line of the answer that holds anything.
   */
  const first = found.split('\n',)
    .map(function trimmed(line,) {
      return line.trim();
    },)
    .find(function holdsSomething(line,) {
      return line.length > 0;
    },);
  if (first === undefined) {
    throw new Error(`${program} is not on PATH, so the service would name an interpreter nothing runs`,);
  }
  return first;
}

//endregion Rendering one unit

//region What the units are rendered with

/**
 Refuses a directory that is not the main checkout, since the units name that checkout's absolute path and a worktree's path is removed
 with the worktree.

 @param repository - the checkout named on the command line

 @param run - how a command is run

 @throws Error when the directory is a linked worktree or not a checkout at all

 @example
 ```ts
 await requireMainCheckout({ repository: '/repo', run, },);
 ```
 */
export async function requireMainCheckout({
  repository,
  run,
}: {
  readonly repository: string;
  readonly run: RunCommand;
},): Promise<void> {
  /**
   What git answered about this directory's own Git directory and the one every worktree of the checkout shares.
   */
  const [own, common,] = await Promise.all([
    run({
      command: 'git',
      words: [
        'rev-parse',
        '--absolute-git-dir',
      ],
      folder: repository,
    },),
    run({
      command: 'git',
      words: [
        'rev-parse',
        '--git-common-dir',
      ],
      folder: repository,
    },),
  ],);
  /**
   The Git directory of this checkout.
   */
  const ownDirectory = own.stdout
    .trim();
  /**
   The Git directory every worktree of it shares.
   */
  const commonDirectory = common.stdout
    .trim();
  if ((own.status !== 0) || (common.status !== 0)
    || (ownDirectory.length === 0)
    || (commonDirectory.length === 0)) {
    throw new Error(`${repository} is not a Git checkout (${common.stderr
      .trim()
      || own.stderr
        .trim()
      || 'git said nothing'})`,);
  }
  if (ownDirectory !== resolve(
    repository,
    commonDirectory,
  )) {
    throw new Error(`${repository} is a linked worktree; run this from the main checkout, whose absolute path the units name`,);
  }
}

//endregion What the units are rendered with

//region Writing a unit file only when it differs

/**
 What writing one unit file did.
 */
export type WrittenUnit = {
  /**
   The file's path.
   */
  readonly path: string;

  /**
   Whether the file on disk was written, which is false when it already held the text.
   */
  readonly written: boolean;
};

/**
 Writes one file only when what it holds differs from the text, so an install that changes nothing leaves its times and watchers alone.

 @param path - the file to write

 @param text - the text it should hold

 @returns the path and whether it was written

 @throws whichever filesystem error writing gives

 @example
 ```ts
 const result = await writeFileOnlyWhenItDiffers({ path: '/home/a/.config/systemd/user/x.service', text, },);
 ```
 */
export async function writeFileOnlyWhenItDiffers({
  path,
  text,
}: {
  readonly path: string;
  readonly text: string;
},): Promise<WrittenUnit> {
  /**
   What the file holds now, or the marker that it is not there.
   */
  const current = await textOfFileOrAbsent(path,);
  if ((current !== NO_FILE_TEXT) && (current === text)) {
    return {
      path,
      written: false,
    };
  }
  await writeFile(
    path,
    text,
  );
  return {
    path,
    written: true,
  };
}

/**
 The marker that no file is there to read.
 */
const NO_FILE_TEXT: unique symbol = Symbol('installing-a-user-unit/no-file-text',);

/**
 Reads a file's text, or answers the marker that no file is there.

 @param path - the file to read

 @returns its text, or the marker when it does not exist

 @throws whichever filesystem error reading gives for anything other than a missing file

 @example
 ```ts
 const current = await textOfFileOrAbsent('/home/a/.config/systemd/user/x.service');
 ```
 */
async function textOfFileOrAbsent(path: string,): Promise<string | typeof NO_FILE_TEXT> {
  try {
    return await readFile(
      path,
      'utf8',
    );
  }
  catch (error) {
    if (errorCodeOf(error,) === 'ENOENT') {
      return NO_FILE_TEXT;
    }
    throw error;
  }
}

//endregion Writing a unit file only when it differs
