/**
 The bounded, promptless host Git queries a rented call makes before any machine is made.

 Every query runs one argument array with no shell and no login prompt, and answers its status and standard output so a
 remote that does not answer is told apart from one that answers with no matching ref.

 Unapproved and non-final: the owner declares completion.

 @module
 */
import {
  gitDeadlineMilliseconds,
  gitProgram,
  promptlessGitSettings,
} from './native-gate-paths.ts';
import { runGateCommand, } from './native-gate-run.ts';

/**
 The sentinel a lookup returns where a repository has no such value.
 */
export const NOT_FOUND: unique symbol = Symbol('the requested Git setting or remote is absent from the repository configuration',);

/**
 What one host Git query answered.
 */
export type GitQueryOutcome = {
  /**
   The command's exit status, minus one when its bound stopped it.
   */
  readonly status: number;
  /**
   What it printed on standard output.
   */
  readonly stdout: string;
};

/**
 Run one bounded Git query in a checkout, with every login prompt turned off.

 @param root - the checkout the query runs in

 @param args - the Git words after `-C <root>`

 @returns the command's status and standard output

 @example
 ```ts
 await gitQueryOutcomeOf({ root: '/work', args: ['rev-parse', 'HEAD'] });
 ```
 */
export async function gitQueryOutcomeOf({
  root,
  args,
}: {
  readonly root: string;
  readonly args: readonly string[];
},): Promise<GitQueryOutcome> {
  /**
   What the bounded Git command answered.
   */
  const outcome = await runGateCommand({
    program: gitProgram,
    args: [
      '-C',
      root,
      ...args,
    ],
    deadlineMilliseconds: gitDeadlineMilliseconds,
    environment: {
      ...process.env,
      ...promptlessGitSettings,
    },
  },);
  return {
    status: outcome.timedOut ? -1 : outcome.status,
    stdout: outcome.stdout,
  };
}

/**
 The one setting a Git configuration names, or {@link NOT_FOUND} when it is not set.

 @param root - the checkout whose configuration is read

 @param key - the setting's own name, never a listing

 @returns the setting's text, or {@link NOT_FOUND}

 @example
 ```ts
 await gitSettingOf({ root: '/work', key: 'branch.main.remote' });
 ```
 */
export async function gitSettingOf({
  root,
  key,
}: {
  readonly root: string;
  readonly key: string;
},): Promise<string | typeof NOT_FOUND> {
  /**
   What Git answered for that one setting.
   */
  const outcome = await gitQueryOutcomeOf({
    root,
    args: [
      'config',
      '--get',
      key,
    ],
  },);
  if (outcome.status !== 0)
    return NOT_FOUND;
  /**
   The setting's value without its newline.
   */
  const value = outcome.stdout.trim();
  return (value.length === 0) ? NOT_FOUND : value;
}
