/**
 Whether Pants can read every `BUILD` file, asked when a range changed one or `pants.toml`.

 One `BUILD` file Pants cannot parse ends every Pants command that reads its package, and no check named it: on
 2026-12-24 a line cut in `package/file-read-ahead/core-rust/BUILD` was found only because a test about something else
 fell over it. `pants list ::` reads them all and names the file and line, in about 12 s on the project's workstation,
 where it lists 288,322 targets, so only its count is printed.

 Imports only `node:` modules and sibling files that do, because the jobs run it with the runner's own Node.

 @module
 */

import { isCiPath, } from './ci-repository-paths.ts';
import { WHOLE_TREE_START, } from './ci-push-checks-types.ts';
import {
  runProgram,
  say,
  sayOnStandardError,
  type ProgramRequest,
  type ProgramResult,
} from './github-actions-step-support.ts';
import { PANTS_PROGRAM, } from './pants-task-invocation.ts';

//region Shapes

/**
 Runs one program and waits for it, as the step programs do.
 */
export type ProgramStarter = (request: ProgramRequest,) => Promise<ProgramResult>;

//endregion Shapes

//region Constants

/**
 The file that configures Pants, which also says which files it reads as `BUILD` files.
 */
const PANTS_CONFIGURATION = 'pants.toml';

/**
 The name Pants reads as a build file, and the start of the other names it reads as one.
 */
const BUILD_FILE_NAME = 'BUILD';

/**
 The arguments that read every `BUILD` file of the repository and nothing else. A glob that matches nothing is not
 reported: `pants.toml` hides `.github/` from Pants, so dozens of such warnings would bury the one error.
 */
const LIST_EVERY_TARGET: readonly string[] = [
  '--no-pantsd',
  '--unmatched-build-file-globs=ignore',
  'list',
  '::',
];

//endregion Constants

//region Whether to look

/**
 Whether a change of one path can change whether Pants reads the `BUILD` files.

 @param path - repository-relative path

 @returns whether it is a `BUILD` file or Pants' configuration

 @example
 ```ts
 isReadByPantsList('package/a/b/BUILD'); // true
 ```
 */
export function isReadByPantsList(path: string,): boolean {
  if (!isCiPath(path,)) return false;
  /**
   The file's name.
   */
  const name = path.slice(path.lastIndexOf('/',) + 1,);
  return (path === PANTS_CONFIGURATION)
    || (name === BUILD_FILE_NAME)
    || name.startsWith(`${BUILD_FILE_NAME}.`,);
}

/**
 Whether the range from one commit to the head changed what `pants list` reads. A range Git cannot list counts as one
 that did.

 @param since - the range's start, or the word for the whole tree

 @param cwd - the checkout

 @param run - runs Git

 @returns whether to look

 @example
 ```ts
 await isWorthLooking({ since: 'whole-tree', cwd: process.cwd() });
 ```
 */
export async function isWorthLooking({
  since,
  cwd,
  run = runProgram,
}: {
  readonly since: string;
  readonly cwd: string;
  readonly run?: ProgramStarter;
},): Promise<boolean> {
  if ((since === '') || (since === WHOLE_TREE_START)) return true;
  /**
   The paths the range changed.
   */
  const changed = await run({
    file: 'git',
    args: [
      'diff',
      '--name-only',
      '--no-renames',
      '-z',
      since,
      'HEAD',
      '--',
    ],
    captureStdout: true,
    cwd,
  },);
  if (changed.status !== 0) return true;
  return changed.stdout
    .split('\0',)
    .some(isReadByPantsList,);
}

//endregion Whether to look

//region Asking Pants

/**
 Lists every target when the range changed what that reads, and says how that went.

 @param since - the range's start, or the word for the whole tree

 @param cwd - the checkout

 @param run - runs Git and Pants

 @returns whether Pants could not read the `BUILD` files

 @example
 ```ts
 await reportPantsReadsBuildFiles({ since: 'whole-tree', cwd: process.cwd() });
 ```
 */
export async function reportPantsReadsBuildFiles({
  since,
  cwd,
  run = runProgram,
}: {
  readonly since: string;
  readonly cwd: string;
  readonly run?: ProgramStarter;
},): Promise<boolean> {
  if (!(await isWorthLooking({
    since,
    cwd,
    run,
  },))) {
    say('BUILD files: the range changed no BUILD file and not pants.toml, so Pants was not asked to read them',);
    return false;
  }
  /**
   What Pants answered; its own error, which names the file and the line, goes to the step's output as it is.
   */
  const listed = await run({
    file: PANTS_PROGRAM,
    args: LIST_EVERY_TARGET,
    captureStdout: true,
    cwd,
  },);
  /**
   How many targets it listed, one a line.
   */
  const targets = listed.stdout
    .split('\n',)
    .filter(function isTarget(line: string,): boolean {
      return line !== '';
    },)
    .length;
  if ((listed.status === 0) && (targets > 0)) {
    say(`BUILD files: Pants read them all and lists ${String(targets,)} targets`,);
    return false;
  }
  sayOnStandardError(`::error::Pants cannot read the BUILD files: pants list :: ended with status ${String(listed.status,)} and listed ${String(targets,)} targets. Its error, printed before this line, names the file and the line.`,);
  return true;
}

//endregion Asking Pants
