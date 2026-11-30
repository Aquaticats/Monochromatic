/**
 What one stand-in answers with: it reads the words of the call it was given, refuses a call that would ask the system service
 manager or end this machine, and otherwise names the real tool the shell in front of it is to become, so a call that is let through
 keeps the words, the descriptors, the process number, the exit status and the signals its caller gave it.

 The shell is not this program: a Node process cannot keep a call's words as the bytes it was given, nor its standard descriptors as
 the caller set them (`the-call-a-stand-in-passes-on.ts` measures both), so it answers and the shell becomes the tool.

 The stand-ins are links this run's guard makes first on the run's `PATH`: `systemctl` and `systemd-run`, because a program the run
 wrote reaches the same links a typed command does, and `reboot`, `poweroff`, `halt` and `shutdown`, which this machine links to
 `systemctl` and which a run may not name at all. On 2026-11-29 a round's own script ran `systemd-run systemd-run --user --scope ...`
 eleven times, and a guard that reads typed commands only could not see any of them.

 @module
 */

import {
  access,
  appendFile,
  constants as fileConstants,
  realpath,
} from 'node:fs/promises';
import { delimiter, } from 'node:path';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { errorCodeOf, } from './error-code-of.ts';
import {
  CALLS_REFUSED_VARIABLE,
  LINK_NAMES_OF_THE_GUARD,
  REAL_SYSTEMCTL_VARIABLE,
  REAL_SYSTEMD_RUN_VARIABLE,
  type AProgramTheGuardStandsInFor,
} from './names-of-the-stand-ins.ts';
import { decisionOfACallToTheSystemManager, } from './refusal-of-a-call-to-the-system-manager.ts';
import type { SystemManagerProgram } from './reading-the-words-of-a-call-to-the-system-manager.ts';

//region Constants

/**
 Where a tool is looked for when this run was handed no path for it, in the order a shell would look.
 */
const FOLDERS_A_SHELL_LOOKS_IN: readonly string[] = [
  '/usr/bin',
  '/bin',
];

/**
 The word this program stands in for when no link of this run's guard named it, which is `systemd-run`, the one whose missing
 `--user` is the shape that reached the system manager on 2026-11-29.
 */
const PROGRAM_WHEN_UNNAMED: SystemManagerProgram = 'systemd-run';

/**
 The codes the operating system answers a path that cannot be run, which is the answer a search moves past rather than reports.

 `ENOENT` is a folder with no such file, `ENOTDIR` a folder that is a file, `EACCES` a file this account may not run, and `ELOOP` a
 link that points at itself.
 */
const CODES_OF_A_PATH_THAT_CANNOT_BE_RUN: ReadonlySet<string> = new Set([
  'EACCES',
  'ELOOP',
  'ENOENT',
  'ENOTDIR',
  'EPERM',
],);

//endregion Constants

//region Types

/**
 What one stand-in's call came to.
 */
export type OutcomeOfAStandInCall =
  | {
    /**
     The real tool this call is passed on to, which is the shell's to become: a Node process cannot keep a call's words or its
     descriptors, so the program that does is the shell the links of this run's guard point at.
     */
    readonly passesOnTo: string;

    /**
     The words to put in front of the call's own words, which are empty for most calls and `--no-ask-password` for a read of the
     system manager.
     */
    readonly inFrontOfTheWords: readonly string[];
  }
    | {
    /**
     The sentence the run is answered with, which is printed and ends the program with the refusal's status.
     */
      readonly refused: string;
    };

/**
 One path a program could be reached at: whether a shell could run it, and whether it is this stand-in rather than the tool.
 */
type ACandidateFound = {
  readonly candidate: string;
  readonly runnable: boolean;
  readonly mine: boolean;
};

/**
 Where the real tool is, or that this run holds none.
 */
type RealToolOfAStandIn =
  | { readonly path: string }
    | { readonly nowhere: true };

//endregion Types

//region Which tool this is

/**
 Says which program this program stands in for, from the name it was started as.

 The shell that passed the call on names the link it was reached by as this program's first argument, because the kernel started that
 shell under the link's path and this program is a child of it. The last segment of that path is the program's name even when the link
 stands in a folder of the run's own.

 @param invokedAs - the path the call was made through, which is the link's own path

 @returns the program it stands in for, which is `systemd-run` when no link of this run's guard named it

 @example
 ```ts
 const program = programOfThisStandIn({ invokedAs: '/run/bin/systemctl', });
 ```
 */
export function programOfThisStandIn({ invokedAs, }: { readonly invokedAs: string },): AProgramTheGuardStandsInFor {
  /**
   The path this program was started as, which is the link's path when a link started it.
   */
  const startedAs = invokedAs;
  /**
   That path's last segment.
   */
  const name = startedAs.slice(startedAs.lastIndexOf('/',) + 1,);
  /**
   The program of this guard that name is, when it is one of them at all.
   */
  const named = LINK_NAMES_OF_THE_GUARD.find(function sameAsThisName(one,) {
    return one === name;
  },);
  return named ?? PROGRAM_WHEN_UNNAMED;
}

//endregion Which tool this is

//region Finding the real tool

/**
 Says whether a path is an executable file a call can be handed to.

 @param path - the path to look at

 @returns whether it can be run

 @throws Error when the file system answers something other than a path that cannot be run, which is a search that cannot go on

 @example
 ```ts
 const runnable = await isRunnable('/usr/bin/systemctl');
 ```
 */
async function isRunnable(path: string,): Promise<boolean> {
  try {
    await access(
      path,
      fileConstants.X_OK,
    );
    return true;
  }
  catch (error) {
    if (CODES_OF_A_PATH_THAT_CANNOT_BE_RUN.has(errorCodeOf(error,),)) {
      return false;
    }
    throw error;
  }
}

/**
 Says whether a path is the stand-in that is asking, which a search along the `PATH` must skip or it would hand the call to itself.

 @param candidate - the path a search found

 @param invokedAs - the path this program was started as

 @returns whether the candidate is this program's own entry, once every link is resolved

 @example
 ```ts
 const mine = await isThisStandIn({ candidate: '/run/bin/systemctl', invokedAs: '/run/bin/systemctl' });
 ```
 */
async function isThisStandIn({
  candidate,
  invokedAs,
}: {
  readonly candidate: string;
  readonly invokedAs: string;
},): Promise<boolean> {
  try {
    return (await realpath(candidate,)) === (await realpath(invokedAs,));
  }
  catch (error) {
    // A path that cannot be resolved is not this program, and running it is the search's own answer; anything else stops the call.
    if (CODES_OF_A_PATH_THAT_CANNOT_BE_RUN.has(errorCodeOf(error,),)) {
      return false;
    }
    throw error;
  }
}

/**
 Finds the real tool: the path the driver wrote into this run's environment, and otherwise the first one this run's `PATH` names
 that is not this stand-in.

 @param program - the tool this program stands in for

 @param environment - this run's environment, which the driver wrote before the run started

 @param invokedAs - the path this program was started as

 @returns the path to hand the call to, or that there is none this run can reach

 @example
 ```ts
 const found = await pathOfTheRealTool({ program: 'systemctl', environment: process.env, invokedAs: process.argv[1] ?? '' });
 ```
 */
export async function pathOfTheRealTool({
  program,
  environment,
  invokedAs,
}: {
  readonly program: SystemManagerProgram;
  readonly environment: Readonly<NodeJS.ProcessEnv>;
  readonly invokedAs: string;
},): Promise<RealToolOfAStandIn> {
  /**
   The path the driver wrote for this tool.
   */
  const written = environment[(program === 'systemctl') ? REAL_SYSTEMCTL_VARIABLE : REAL_SYSTEMD_RUN_VARIABLE];
  if ((written !== undefined) && (written !== '')
    && await isRunnable(written,)) {
    return { path: written, };
  }
  /**
   The folders this run's `PATH` names, then the ones a shell would look in.
   */
  const folders = (environment.PATH ?? '').split(delimiter,)
    .filter(function named(folder,) {
      return folder !== '';
    },);
  /**
   Every path this run could reach the tool at, in the order a shell would try them.
   */
  const candidates = [
    ...folders,
    ...FOLDERS_A_SHELL_LOOKS_IN,
  ].map(function inThisFolder(folder,) {
    return `${folder}/${program}`;
  },);
  /**
   Whether each candidate can be run, and whether it is this stand-in rather than the tool.
   */
  const found = await Promise.all(candidates.map(async function readOne(candidate,): Promise<ACandidateFound> {
    return {
      candidate,
      runnable: await isRunnable(candidate,),
      mine: await isThisStandIn({
        candidate,
        invokedAs,
      },),
    };
  },),);
  /**
   The first candidate that is the tool rather than this guard.
   */
  const real = found.find(function notThisStandIn(one,) {
    return one.runnable && (!one.mine);
  },);
  return (real === undefined) ? { nowhere: true, } : { path: real.candidate, };
}

//endregion Finding the real tool

//region Answering the call

/**
 Notes one refused call in the file the driver named, so a reader of the run finds the attempts even when the model that made them
 said nothing about them.

 A refusal this cannot note is still a refusal: the sentence says the note was not written, and the call is refused either way.

 @param refused - the sentence the run is answered with

 @param words - the words the call was given

 @param program - the tool the call named

 @param environment - this run's environment, which names the file

 @returns the sentence, with what went wrong when the note could not be written

 @example
 ```ts
 const answered = await withTheRefusalNoted({ refused, words, program: 'systemctl', environment: process.env });
 ```
 */
async function withTheRefusalNoted({
  refused,
  words,
  program,
  environment,
}: {
  readonly refused: string;
  readonly words: readonly string[];
  readonly program: AProgramTheGuardStandsInFor;
  readonly environment: Readonly<NodeJS.ProcessEnv>;
},): Promise<string> {
  /**
   The file the driver named for these refusals.
   */
  const file = environment[CALLS_REFUSED_VARIABLE];
  if ((file === undefined) || (file === '')) {
    return refused;
  }
  try {
    await appendFile(
      file,
      `${JSON.stringify({
      at: new Date().toISOString(),
      program,
      words,
    },)}\n`,
    );
    return refused;
  }
  catch (error) {
    return `${refused} (This refusal could not be noted in ${file}: ${caughtValueText(error,)}.)`;
  }
}

/**
 Runs one call to a program this guard stands in front of: answers it with a refusal, or becomes the real tool in this same process.

 A name that only ends the machine is always refused, so the real tool is looked for only after the decision says a manager client is
 the one to run.

 @param program - the program this entry stands in for

 @param words - the words after the program's own name

 @param environment - this run's environment, which the real tool is handed untouched

/**
 Runs one call to a program this guard stands in front of: answers it with a refusal, or says which real tool the shell in front
 of this program is to become and with which words.

 A name that only ends the machine is always refused, so the real tool is looked for only after the decision says a manager client is
 the one to run.

 @param program - the program this answer is for

 @param words - the words after the program's own name

 @param environment - this run's environment, which the real tool is handed untouched

 @param invokedAs - the path the call was made through, which is the link's own path

 @returns the real tool and the words to put in front of the call's own, or the sentence that refuses it

 @throws Error when the real tool cannot be found, before any call is made

 @example
 ```ts
 const outcome = await outcomeOfACallToTheSystemManager({ program: 'systemctl', words: ['--user', 'is-active', 'a.service'], environment: process.env, invokedAs: '/run/bin/systemctl' });
 ```
 */
export async function outcomeOfACallToTheSystemManager({
  program,
  words,
  environment,
  invokedAs,
}: {
  readonly program: AProgramTheGuardStandsInFor;
  readonly words: readonly string[];
  readonly environment: NodeJS.ProcessEnv;
  readonly invokedAs: string;
},): Promise<OutcomeOfAStandInCall> {
  /**
   What the guard decides about these words.
   */
  const decision = decisionOfACallToTheSystemManager({
    program,
    words,
  },);
  if ('refused' in decision) {
    return {
      refused: await withTheRefusalNoted({
        refused: decision.refused,
        words,
        program,
        environment,
      },),
    };
  }
  /**
   Where the real tool is.
   */
  const realTool = await pathOfTheRealTool({
    program: decision.program,
    environment,
    invokedAs,
  },);
  if ('nowhere' in realTool) {
    throw new Error(
      `the system-manager guard stands in for \`${program}\` and cannot find the real \`${program}\`: ${REAL_SYSTEMCTL_VARIABLE} and ${REAL_SYSTEMD_RUN_VARIABLE} name no runnable path, and no folder of this run's PATH holds one but this guard. Nothing was sent, so no dialog was opened.`,
    );
  }
  return {
    passesOnTo: realTool.path,
    inFrontOfTheWords: decision.inFrontOfTheWords,
  };
}

//endregion Answering the call
