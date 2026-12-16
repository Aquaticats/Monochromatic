/**
 What the stand-in Pi of the check after a merge to this package's source is: the two behaviours the check's shell program gives it, the
 name it reads that behaviour from, and the command name and description a Pi whose masking extension is loaded answers with.

 The program itself is `a-stand-in-pi-that-takes-a-turn.ts`, which is started by the driver as its Pi and never imported: everything a
 caller needs to know about it is here, so the words this file holds and the words that program writes cannot drift apart.

 @module
 */

//region Constants

/**
 The variable the shell program the check writes names this stand-in's behaviour in.
 */
export const STAND_IN_PI_BEHAVIOUR_VARIABLE = 'A_CHECK_OF_A_START_STAND_IN_PI';

/**
 The behaviour of a stand-in that answers the start's three questions and takes the prompt, which is what a round that started looks
 like.
 */
export const A_TURN_BEHAVIOUR = 'a-turn';

/**
 The behaviour of a stand-in that takes one turn and asks for one issue with `gh`, which is how the check after a merge sees
 whether the run it started can reach its login.
 */
export const GH_LOGIN_BEHAVIOUR = 'a-turn-and-a-gh-login';

/**
 The behaviour of a stand-in that reads every message and answers none, which is what a Pi whose session never loads looks like.
 */
export const NOTHING_BEHAVIOUR = 'nothing';

/**
 The behaviours, in the order the check's own tests name them.
 */
export const STAND_IN_PI_BEHAVIOURS: readonly string[] = [
  A_TURN_BEHAVIOUR,
  GH_LOGIN_BEHAVIOUR,
  NOTHING_BEHAVIOUR,
];

/**
 The file under the run's temporary folder in which the stand-in writes what its `gh issue view` answered.
 */
export const GH_LOGIN_FILE_NAME = 'gh-login.json';

/**
 The issue the check asks for, whose number is enough to prove the command reached GitHub with the run's login.
 */
export const THE_ISSUE_THE_CHECK_ASKS_FOR = '6998';

/**
 The repository that issue is in, which the check names so its throwaway repository needs no remote of its own.
 */
export const THE_REPOSITORY_THE_ISSUE_IS_IN = 'Aquaticats/Monochromatic';

/**
 The command name the masking extension registers, copied from `MASKING_ARMED_COMMAND` in `./secret-values-handed-to-pi.ts`, which is
 the name the driver compares this stand-in's command list against.
 */
const MASKING_ARMED_COMMAND = 'secret-value-masking';

/**
 The reply the stand-in's agent sends, which the driver records as the run's last assistant message.
 */
export const STAND_IN_REPLY = 'the stand-in Pi took the prompt';

/**
 The session file the stand-in names, relative to the run folder Pi is handed as its temporary folder: the file a run masks at rest
 once it is over, which the stand-in creates as a real Pi creates its own session.
 */
const SESSION_FILE_NAME = 'a-stand-in-session.jsonl';

//endregion Constants

//region The command list a Pi with the masking loaded answers

/**
 The description the masking extension registers its command with, built the way `maskingArmedDescription({ count })` in
 `./secret-values-handed-to-pi.ts` builds it.

 @param count - how many values of this machine's secret environment the driver handed Pi

 @returns the description, which the driver compares with what it handed over

@example
 ```ts
 const description = maskingArmedDescriptionOf({ count: 0, },);
 ```
 */
export function maskingArmedDescriptionOf({ count, }: { readonly count: number },): string {
  return `masked ${String(count,)} secret value(s) of this machine in every tool result`;
}

/**
 The command list this stand-in answers `get_commands` with: the two commands a Pi session always lists, and the masking command
 registered with the count this machine handed over.

 @param handedOver - how many values the driver handed over

 @returns the commands, in the shape Pi answers them

@example
 ```ts
 const commands = commandListOf({ handedOver: 0, },);
 ```
 */
export function commandListOf({ handedOver, }: { readonly handedOver: number },): readonly unknown[] {
  return [
    { name: 'bash', },
    { name: 'edit', },
    {
      name: MASKING_ARMED_COMMAND,
      description: maskingArmedDescriptionOf({ count: handedOver, },),
    },
  ];
}

//endregion The command list a Pi with the masking loaded answers

//region The paths the stand-in names

/**
 The session file the stand-in names, which a Pi keeps under the temporary folder it was handed.

 @param temporaryFolder - the folder the driver named as this Pi's temporary folder, or nothing when it named none

 @returns the session file's path, which a run masks at rest once it is over

@example
 ```ts
 const file = standInSessionFileIn({ temporaryFolder: '/tmp/a-run', },);
 ```
 */
export function standInSessionFileIn({ temporaryFolder, }: { readonly temporaryFolder?: string },): string {
  return (temporaryFolder === undefined)
    ? SESSION_FILE_NAME
    : `${temporaryFolder}/${SESSION_FILE_NAME}`;
}

//endregion The paths the stand-in names
