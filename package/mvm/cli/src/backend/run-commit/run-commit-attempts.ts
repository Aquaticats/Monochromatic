/**
 Which provider attempts can receive the files `run-commit --push` names and
 run the command as `--as-normal-user` asks, passing over the others in one
 sentence each.

 @module
 */

import { attemptsThatCanRunAsNormalUser, } from './normal-user.ts';
import type { RunCommitAttempt, } from './port.ts';

//region Attempts

/**
 Keeps the provider attempts whose port can receive pushed files, passing over
 the others in one sentence each, and refusing in one sentence when none is left.

 @param attempts - provider attempts in the order they are tried

 @param notePassover - records one offer passed over

 @param requested - whether the caller named any `--push` file

 @param rl - logger

 @returns the attempts that can receive the pushed files

 @throws Error when a pushed file was asked for and no attempt can receive it

 @example
 ```ts
 attemptsThatCanPushFiles({ attempts: [], notePassover() {}, requested: false, rl });
 ```
 */
export function attemptsThatCanPushFiles({
  attempts,
  notePassover,
  requested,
  rl,
}: {
  readonly attempts: readonly RunCommitAttempt[];
  readonly notePassover: (reason: string,) => void;
  readonly requested: boolean;
  readonly rl: { readonly info: (line: string,) => void; };
},): readonly RunCommitAttempt[] {
  if (!requested)
    return attempts;
  /**
   Attempts whose port can receive pushed files.
   */
  const kept: RunCommitAttempt[] = [];
  /**
   Sentences of the offers passed over.
   */
  const passed: string[] = [];
  for (const attempt of attempts) {
    /**
     Port and provider word of this attempt.
     */
    const {
      port,
      provider,
    } = attempt;
    if (port.pushFile !== undefined) {
      kept.push(attempt,);
      continue;
    }
    passed.push(
      `mvm run-commit --push cannot put files on the ${provider} backend: it cannot receive a pushed file`,
    );
  }
  /**
   First offer passed over, when one was.
   */
  const [firstPassed,] = passed;
  if ((kept.length === 0) && (firstPassed !== undefined))
    throw new Error(firstPassed,);
  for (const sentence of passed) {
    rl.info(sentence,);
    notePassover(sentence,);
  }
  return kept;
}

/**
 Keeps the provider attempts that can receive the pushed files and run the
 command as the normal account when asked, refusing in one sentence when none is
 left.

 @param asNormalUser - whether the caller asked for the normal account

 @param attempts - provider attempts in the order they are tried

 @param notePassover - records one offer passed over

 @param pushesRequested - whether the caller named any `--push` file

 @param rl - logger

 @returns the attempts that can run the whole job

 @throws Error when no attempt can receive the pushed files or run as the normal account

 @example
 ```ts
 attemptsThatCanTakeJob({ asNormalUser: false, attempts: [], notePassover() {}, pushesRequested: false, rl });
 ```
 */
export function attemptsThatCanTakeJob({
  asNormalUser,
  attempts,
  notePassover,
  passovers,
  pushesRequested,
  rl,
}: {
  readonly asNormalUser: boolean;
  readonly attempts: readonly RunCommitAttempt[];
  readonly notePassover?: (reason: string,) => void;
  readonly passovers?: string[];
  readonly pushesRequested: boolean;
  readonly rl: { readonly info: (line: string,) => void; };
},): readonly RunCommitAttempt[] {
  /**
   Records one passed-over offer in the caller's list and through its callback.

   @param reason - sentence naming the offer and why it was passed over
   */
  function note(reason: string,): void {
    passovers?.push(reason,);
    notePassover?.(reason,);
  }
  /**
   Attempts that can receive the pushed files.
   */
  const pushable = attemptsThatCanPushFiles({
    attempts,
    notePassover: note,
    requested: pushesRequested,
    rl,
  },);
  return attemptsThatCanRunAsNormalUser({
    asNormalUser,
    attempts: pushable,
    notePassover: note,
    rl,
  },);
}

//endregion Attempts
