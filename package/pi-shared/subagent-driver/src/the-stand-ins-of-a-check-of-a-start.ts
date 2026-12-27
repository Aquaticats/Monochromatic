/**
 The folders and programs one check of a start after a merge to this package's source makes: a throwaway repository with one commit, a
 runs folder of its own, a home of its own, the stand-ins the launcher and the driver find on their `PATH`, and the files a check reads
 back.

 Every program here is written under the check's scratch folder, and each is a stand-in for something a real start would ask of this
 machine: the service manager, `launcher`, and Pi. Nothing the check writes starts a unit of this machine, and no folder of this machine's
 real runs folder is read or written: `systemd-run` runs the unit's own command in this process's place, and every path a start is given
 lies under the scratch folder.

 @module
 */

import { execFile, } from 'node:child_process';
import {
  chmod,
  mkdir,
  writeFile,
} from 'node:fs/promises';
import {
  delimiter,
  join,
} from 'node:path';
import { env, } from 'node:process';
import { promisify, } from 'node:util';
import {
  fixtureGitEnvironment,
  standingGitProgram,
} from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';

//region Constants

/**
 Milliseconds in one second, which a `git` question's bound is counted in.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 The mode of every program this check writes, which the check alone runs.
 */
const PROGRAM_MODE = 0o700;

/**
 The mode of a folder this check makes, which the check alone reads.
 */
const FOLDER_MODE = 0o700;

/**
 Seconds one `git` question of the check's own may take, which is the throwaway repository's init and commit.
 */
const GIT_SECONDS = 120;

/**
 `execFile` with a promise result, typed through Node's own adapter contract.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;

/**
 Runs a program without a shell and waits for it to end.
 */
const execFileAsync: typeof execFile.__promisify__ = promisifyExecFile(execFile,);

//endregion Constants

//region Writing a program

/**
 Writes one program of the check, and makes it executable.

 @param folder - the folder the program is written in

 @param name - the program's name, which is what a start resolves on its `PATH`

 @param body - the shell lines after the program's own `#!/bin/sh` line

 @returns the program's path

 @example
 ```ts
 await writeProgram({ folder: bin, name: 'pi', body: 'exit 0\n', },);
 ```
 */
export async function writeProgram({
  folder,
  name,
  body,
}: {
  readonly folder: string;
  readonly name: string;
  readonly body: string;
},): Promise<string> {
  /**
   The program's file.
   */
  const file = join(
    folder,
    name,
  );
  await mkdir(
    folder,
    { recursive: true, },
  );
  await writeFile(
    file,
    `#!/bin/sh\n${body}`,
  );
  await chmod(
    file,
    PROGRAM_MODE,
  );
  return file;
}

//endregion Writing a program

//region The throwaway repository

/**
 Makes the throwaway repository the check's start runs in, with one commit on `main` so a run's base names a commit.

 @param repository - the folder the repository is made in

 @returns the commit the repository's `main` names

 @throws Error when git did not make the repository or its commit, naming what it said

 @example
 ```ts
 const commit = await makeAThrowawayRepository('~/temp/agent/a-check/repository',);
 ```
 */
export async function makeAThrowawayRepository(repository: string,): Promise<string> {
  await mkdir(
    repository,
    {
      recursive: true,
      mode: FOLDER_MODE,
    },
  );
  await writeFile(
    join(
      repository,
      'README.md',
    ),
    'The throwaway repository of one check of a start after a merge to this package\'s source.\n',
  );
  await mkdir(
    join(
      repository,
      '.chromapm',
    ),
    { recursive: true, },
  );
  await writeFile(
    join(
      repository,
      '.chromapm',
      'environment.list',
    ),
    '',
  );
  // The commit names its paths, which this repository's Git wrapper requires and which a commit made from a folder alone would not
  // satisfy: a guard a check bypasses is a guard the merge owner's own commands also bypass.
  await git({
    folder: repository,
    words: [
      'init',
      '--quiet',
      '--initial-branch=main',
      '.',
    ],
  },);
  await git({
    folder: repository,
    words: [
      'add',
      '--',
      'README.md',
      '.chromapm/environment.list',
    ],
  },);
  await git({
    folder: repository,
    words: [
      '-c',
      'user.name=a check of a start',
      '-c',
      'user.email=a-check-of-a-start@example.invalid',
      'commit',
      '--quiet',
      '--message=the first commit of the check\'s throwaway repository',
      '--',
      'README.md',
      '.chromapm/environment.list',
    ],
  },);
  /**
   What the repository's `main` names now.
   */
  const { stdout, } = await execFileAsync(
    standingGitProgram,
    [
      'rev-parse',
      '--verify',
      'main',
    ],
    {
      cwd: repository,
      env: fixtureGitEnvironment(),
    },
  );
  return stdout.trim();
}

/**
 Reads one field of a caught value, which is an error object this cannot name.

 @param caught - what the command threw, known to be an object

 @param key - the field's name

 @returns the field's value, as anything

 @example
 ```ts
 const status = fieldOfCaught({ caught, key: 'code', },);
 ```
 */
function fieldOfCaught({
  caught,
  key,
}: {
  readonly caught: object;
  readonly key: string;
},): unknown {
  return Reflect.get(
    caught,
    key,
  );
}

/**
 Reads what git said about a command it ended with a failure, when the failure carries it.

 @param caught - what the command threw

 @returns git's standard error, or nothing when the failure carries none

 @example
 ```ts
 const said = saidOf({ caught, },);
 ```
 */
function saidOf({ caught, }: { readonly caught: unknown },): string {
  if ((typeof caught) !== 'object') {
    return '';
  }
  if (caught === null) {
    return '';
  }
  /**
   The failure's standard error, when the failure carries one.
   */
  const said = fieldOfCaught({
    caught,
    key: 'stderr',
  },);
  return ((typeof said) === 'string') ? said : '';
}

/**
 Runs one git command of the check's own, which makes the throwaway repository and nothing else.

 @param folder - the folder the command runs in

 @param words - the command's words, each kept whole

 @throws Error when git ended with a status other than the one the commit it was asked for ends with, naming what it said

 @example
 ```ts
 await git({ folder: '/repo', words: ['init', '--quiet', '.',], },);
 ```
 */
async function git({
  folder,
  words,
}: {
  readonly folder: string;
  readonly words: readonly string[];
},): Promise<void> {
  try {
    await execFileAsync(
      standingGitProgram,
      [...words,],
      {
        cwd: folder,
        env: fixtureGitEnvironment(),
        timeout: GIT_SECONDS * MILLISECONDS_PER_SECOND,
        killSignal: 'SIGKILL',
      },
    );
  }
  catch (caught) {
    /**
     What git said, when the failure carries it.
     */
    const said = saidOf({ caught, },);
    throw new Error(
      `git ${words.join(' ',)} in ${folder} ended with a failure${((typeof said) === 'string') && (said.trim() !== '') ? `: ${said.trim()}` : ''}`,
      { cause: caught, },
    );
  }
}

//endregion The throwaway repository

//region The words one stand-in start is given

/**
 The `PATH` a session would get, which is this command's own with the check's programs in front: the caller's `git` and the rest of
 the session's programs stay behind the stand-ins, as a session's own do.

 @param programFolder - the folder the check's programs are in
 

 @returns the `PATH` the session's processes are given
 

 @example
 ```ts
 const path = sessionPathOfAStart({ programFolder: '~/temp/agent/a-check/bin', },);
 ```
 */
export function sessionPathOfAStart({ programFolder, }: { readonly programFolder: string },): string {
  return [
    programFolder,
    env.PATH ?? '',
  ].filter(function isAValue(value,) {
    return value !== '';
  },)
    .join(delimiter,);
}

//endregion The words one stand-in start is given
