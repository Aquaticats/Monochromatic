/**
 Git for the throwaway repository of a test in this package: the standing Git with the shared fixture environment, answering the way
 the package's own runner answers.

 The package's own runner adds to the environment it inherits, so a repository asked through it is handed this account's session
 and reaches the account's commit service. This one starts from the shared fixture environment, which leaves the session out.

 A fixture whose child runs the wrapper needs a folder of its own with a short runtime directory and a disposer that ends the
 wrapper's commit service; `throwaway-git-folder-fixture.ts` makes one.

 @module
 */

import { execFile, } from 'node:child_process';
import { promisify, } from 'node:util';
import {
  fixtureGitEnvironment,
  standingGitProgram,
} from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';
import {
  type CommandOutput,
  outputOfACommandThatThrew,
} from '../dist/final/node/index.mjs';

/**
 `execFile` with a promise result, typed through Node's own adapter contract.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;

/**
 Runs a program without a shell and waits for it to end.
 */
export const execFileAsync: typeof execFile.__promisify__ = promisifyExecFile(execFile,);

/**
 The variables git is asked with, so a fixture never waits for a prompt.
 */
export const GIT_ENVIRONMENT: Readonly<Record<string, string>> = {
  GIT_ASKPASS: '',
  GIT_TERMINAL_PROMPT: '0',
};

/**
 One program run with a fixture's environment, answering the way the package's own runner answers a failure.

 @param program - the program to start

 @param words - its words

 @param folder - where it runs

 @param environment - the variables it is given

 @returns what it printed and how it ended

 @example
 ```ts
 const made = await runProgram({ program: '/usr/bin/git', words: ['init',], folder: '/repo', environment: {}, });
 ```
 */
export async function runProgram({
  program,
  words,
  folder,
  environment,
}: {
  readonly program: string;
  readonly words: readonly string[];
  readonly folder: string;
  readonly environment: NodeJS.ProcessEnv;
},): Promise<CommandOutput> {
  try {
    /**
     What the command printed.
     */
    const done = await execFileAsync(
      program,
      [...words,],
      {
        cwd: folder,
        env: environment,
        encoding: 'utf8',
        timeout: 60_000,
        killSignal: 'SIGKILL',
      },
    );
    return {
      status: 0,
      stdout: done.stdout,
      stderr: done.stderr,
    };
  }
  catch (caught) {
    return outputOfACommandThatThrew(caught,);
  }
}

/**
 The Git runner a test hands the package: the standing Git with the shared fixture environment, answering every failure as a
 command that ended, so no throwaway repository reaches this account's commit service.

 @param words - git's own words

 @param folder - the folder git is asked from

 @param environment - variables set on top of the fixture's, such as `GIT_DIR`

 @returns what git printed and how it ended

 @example
 ```ts
 const made = await fixtureGit({ words: ['init', '-q', '-b', 'main',], folder: checkout, },);
 ```
 */
export async function fixtureGit({
  words,
  folder,
  environment = {},
}: {
  readonly words: readonly string[];
  readonly folder: string;
  readonly environment?: Readonly<Record<string, string>>;
}): Promise<CommandOutput> {
  return await runProgram({
    program: standingGitProgram,
    words,
    folder,
    environment: {
      ...fixtureGitEnvironment(),
      ...GIT_ENVIRONMENT,
      ...environment,
    },
  },);
}
