/**
 A command of this package that starts another one, and how it is kept from starting a copy of itself.

 The project forbids a program that starts itself again ("We should never invoke ourselves recursively.", quoted in
 `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`), and rule `SPG` asks
 every automation that starts agent sessions for an explicit guard against recursion. The starter of held batches starts the
 launcher, the launcher starts the command that starts a batch's unit, and none of them may start itself: the name of the program
 that started a command is handed to it, and a command that reads its own name there refuses before it does anything.

 @module
 */

/**
 The variable that carries the name of the command that started this one.
 */
export const STARTED_BY_VARIABLE = 'MONOCHROMATIC_ROUND_TOOL_STARTED_BY';

/**
 An environment as these commands read it, which is the environment Node hands a process: every variable a name holds, and an
 absent one for the rest.
 */
export type RoundToolEnvironment = Readonly<NodeJS.ProcessEnv>;

/**
 A command that was started by a copy of itself.
 */
export class StartedByItselfError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'StartedByItselfError';
}

/**
 Refuses a command that the environment says was started by a copy of itself.

 @param command - the command's own name

 @param environment - the environment the command was started with

 @throws StartedByItselfError when the command that started this one is this one

 @example
 ```ts
 refuseWhenStartedByItself({ command: 'a', environment: { MONOCHROMATIC_ROUND_TOOL_STARTED_BY: 'a' }, });
 ```
 */
export function refuseWhenStartedByItself({
  command,
  environment,
}: {
  readonly command: string;
  readonly environment: RoundToolEnvironment;
},): void {
  if (environment[STARTED_BY_VARIABLE] === command) {
    throw new StartedByItselfError(
      `${command} was started by a copy of itself, which the project forbids: a command of this package starts another one, never itself. Nothing was started.`,
    );
  }
}

/**
 Reads the environment a command hands the one it starts, which is this command's own with the name of the starter in it.

 @param command - the command's own name

 @param environment - the environment the command was started with

 @returns the environment the command it starts gets

 @example
 ```ts
 const environment = environmentForTheChild({ command: 'a', environment: {} },);
 ```
 */
export function environmentForTheChild({
  command,
  environment,
}: {
  readonly command: string;
  readonly environment: RoundToolEnvironment;
},): Record<string, string> {
  /**
   The environment as the child reads it, which is every variable this command was given that holds a value.
   */
  const child: Record<string, string> = {};
  for (const [name, value,] of Object.entries(environment,)) {
    if (value !== undefined) {
      child[name] = value;
    }
  }
  child[STARTED_BY_VARIABLE] = command;
  return child;
}
