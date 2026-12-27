/**
 Writes the files and runs the Git steps of the daily update's whole-path fixture repository.

 @module
 */

import {
  chmod,
  mkdir,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';
import {
  fixtureGitEnvironment,
  standingGitProgram,
} from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';

import { run, } from './daily-update-whole-path-programs-fixture.ts';

/**
 Writes a file, making its folder first.

 @param path - absolute path

 @param content - text

 @throws Error when the folder or file cannot be written

 @example
 ```ts
 await put({ path: '/r/a/b', content: 'x', },);
 ```
 */
export async function put({
  path,
  content,
}: {
  readonly path: string;
  readonly content: string;
},): Promise<void> {
  await mkdir(
    dirname(path,),
    { recursive: true, },
  );
  await writeFile(
    path,
    content,
  );
}

/**
 Permission bits of a stand-in program: the owner may read, write and run it, others may read and run it.
 */
const EXECUTABLE_MODE = 0o755;

/**
 Writes an executable with the given content into a folder.

 @param directory - folder

 @param name - file name

 @param content - script text starting with a shebang

 @throws Error when the folder or file cannot be written

 @example
 ```ts
 await putExecutable({ directory: '/r/bin', name: 'gh', content: '#!/usr/bin/env node\n', },);
 ```
 */
export async function putExecutable({
  directory,
  name,
  content,
}: {
  readonly directory: string;
  readonly name: string;
  readonly content: string;
},): Promise<void> {
  /**
   Absolute path of the executable.
   */
  const path = join(
    directory,
    name,
  );
  await put({
    path,
    content,
  },);
  await chmod(
    path,
    EXECUTABLE_MODE,
  );
}

/**
 Runs one `git` step in the repository.

 @param args - arguments after `git`

 @param root - absolute path of the repository

 @param environment - process environment for `git`

 @throws Error when `git` exits with a nonzero status

 @example
 ```ts
 await runGitStep({ args: ['init',], root: '/r', environment, },);
 ```
 */
export async function runGitStep({
  args,
  root,
  environment,
}: {
  readonly args: readonly string[];
  readonly root: string;
  readonly environment: Readonly<Record<string, string>>;
},): Promise<void> {
  /**
   How the `git` step ended.
   */
  const result = await run({
    program: standingGitProgram,
    args,
    directory: root,
    environment: {
      ...environment,
      ...fixtureGitEnvironment(),
    },
  },);
  if (result.exitCode !== 0)
    throw new Error(`git ${args.join(' ',)} exited with status ${result.exitCode}: ${result.stderr}`,);
}
