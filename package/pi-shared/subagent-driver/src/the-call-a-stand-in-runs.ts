/**
 What one stand-in does with the call it was given: reads the words, refuses a call that would ask the system service manager or end
 this machine, and otherwise becomes the real tool in the same process, so a call that is let through keeps its exit status, its
 output and its signals.

 The stand-ins are links this run's guard makes first on the run's `PATH`: `systemctl` and `systemd-run`, because a program the run
 wrote reaches the same links a typed command does, and `reboot`, `poweroff`, `halt` and `shutdown`, which this machine links to
 `systemctl` and which a run may not name at all. On 2026-11-29 a round's own script ran `systemd-run systemd-run --user --scope ...`
 eleven times, and a guard that reads typed commands only could not see any of them.

 @module
 */

import { randomBytes, } from 'node:crypto';
import {
  access,
  appendFile,
  constants as fileConstants,
  realpath,
} from 'node:fs/promises';
import { delimiter, } from 'node:path';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { sessionDaemonMemoryMax, } from '@monochromatic-dev/mvm-cli/ts/session-daemon-memory.ts';
import { SESSION_DAEMON_UNIT_OPTION, } from '@monochromatic-dev/mvm-cli/ts/session-daemon-unit.ts';
import { errorCodeOf, } from './error-code-of.ts';
import {
  CALLS_REFUSED_VARIABLE,
  LINK_NAMES_OF_THE_GUARD,
  REAL_SYSTEMCTL_VARIABLE,
  REAL_SYSTEMD_RUN_VARIABLE,
  UNITS_STARTED_VARIABLE,
  UNIT_PREFIX_VARIABLE,
  isSharedLibvirtService,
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

/**
 How many bytes of a fresh identifier a unit name the guard generates for a call that named none carries, which is enough to tell
 two calls of one run apart.
 */
const UNIT_NAME_RANDOM_BYTES = 4;

//endregion Constants

//region Types

/**
 What one stand-in's call came to.
 */
export type OutcomeOfAStandInCall =
  | {
    /**
     The real tool this call became, in this same process.
     */
    readonly ran: string;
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

/**
 What becoming the real tool needs, so a test can watch the words without replacing the test's own process.
 */
export type BecomingTheRealTool = (request: {
  readonly file: string;
  readonly words: readonly string[];
  readonly environment: NodeJS.ProcessEnv;
},) => void;

//endregion Types

//region Which tool this is

/**
 Says which program this program stands in for, from the name it was started as.

 `process.argv[1]` is the link's own path, because the kernel starts the entry with the link's path and Node resolves the link only
 afterwards, so the last segment is the program's name even when the link stands in a folder of the run's own.

 @param argv - the words this program was started with, the program's own path first

 @returns the program it stands in for, which is `systemd-run` when no link of this run's guard named it

 @example
 ```ts
 const program = programOfThisStandIn({ argv: ['/node', '/run/bin/systemctl', 'status'], });
 ```
 */
export function programOfThisStandIn({ argv, }: { readonly argv: readonly string[] },): AProgramTheGuardStandsInFor {
  /**
   The path this program was started as, which is the link's path when a link started it.
   */
  const startedAs = argv[1] ?? '';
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

//region Running the call

/**
 Replaces this process with the real tool, keeping its number, its descriptors and its environment.

 @param request - the tool, the words, and the environment

 @throws Error when this Node cannot replace a process, which ends the call rather than running it another way

 @example
 ```ts
 becomeTheRealTool({ file: '/usr/bin/systemctl', words: ['systemctl', '--user', 'is-active', 'a.service'], environment: process.env });
 ```
 */
function becomeTheRealTool(request: {
  readonly file: string;
  readonly words: readonly string[];
  readonly environment: NodeJS.ProcessEnv;
},): void {
  if ((typeof process.execve) !== 'function') {
    throw new Error(
      `this Node cannot replace a process (\`process.execve\` is missing), so the system-manager guard cannot become the \`${request.words[0] ?? ''}\` it was asked for. Nothing was sent, so no dialog was opened.`,
    );
  }
  process.execve(
    request.file,
    request.words,
    request.environment,
  );
}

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
 Makes a fresh unit name for a call that named none, with the run's prefix so a reader and the driver's manifest can tell whose unit
 it is.

 @param prefix - the run's unit prefix, which the driver wrote into this run's environment

 @returns a unit name without its suffix

 @example
 ```ts
 const name = newUnitNameOf({ prefix: 'pi-copy-route-1', });
 ```
 */
function newUnitNameOf({ prefix, }: { readonly prefix: string },): string {
  /**
   Fresh bytes, as lowercase hexadecimal, so two calls of one run never ask the manager for one name.
   */
  const identifier = randomBytes(UNIT_NAME_RANDOM_BYTES)
    .toString('hex',);
  return `${prefix}-${String(process.pid,)}-${identifier}`;
}

/**
 Notes the unit one allowed call starts in the run's manifest, so the driver can end every unit the run started when the run ends.

 A manifest this cannot write is a problem the call is refused with: a unit the driver cannot find again would outlive the run, so the
 call is not sent rather than sent unrecorded.

 @param unit - the unit the call starts, with its suffix

 @param environment - this run's environment, which names the manifest file

 @returns the problem in words, or nothing when the unit was noted or the run keeps no manifest

 @example
 ```ts
 const problem = await withTheUnitNoted({ unit: 'probe.scope', environment: process.env, });
 ```
 */
async function withTheUnitNoted({
  unit,
  environment,
}: {
  readonly unit: string;
  readonly environment: Readonly<NodeJS.ProcessEnv>;
},): Promise<{ readonly problem?: string }> {
  /**
   The file the driver named for the units its agent starts.
   */
  const file = environment[UNITS_STARTED_VARIABLE];
  if ((file === undefined) || (file === '')) {
    return {};
  }
  try {
    await appendFile(
      file,
      `${JSON.stringify({ unit, })}\n`,
    );
    return {};
  }
  catch (error) {
    return { problem: `the unit ${unit} could not be recorded in ${file}: ${caughtValueText(error,)}`, };
  }
}

/**
 Runs one call to a program this guard stands in front of: answers it with a refusal, or becomes the real tool in this same process.

 A name that only ends the machine is always refused, so the real tool is looked for only after the decision says a manager client is
 the one to run.

 @param program - the program this entry stands in for

 @param words - the words after the program's own name

 @param environment - this run's environment, which the real tool is handed untouched

 @param invokedAs - the path this program was started as

 @param becomes - what replaces the process with the real tool, which is `process.execve` unless a test watches instead

 @returns what the call came to, which in production is nothing because the process was replaced

 @throws Error when the real tool cannot be found, before any call is made

 @example
 ```ts
 const outcome = await outcomeOfACallToTheSystemManager({ program: 'systemctl', words: ['--user', 'is-active', 'a.service'], environment: process.env, invokedAs: process.argv[1] ?? '' });
 ```
 */
export async function outcomeOfACallToTheSystemManager({
  program,
  words,
  environment,
  invokedAs,
  becomes,
}: {
  readonly program: AProgramTheGuardStandsInFor;
  readonly words: readonly string[];
  readonly environment: NodeJS.ProcessEnv;
  readonly invokedAs: string;
  readonly becomes?: BecomingTheRealTool;
},): Promise<OutcomeOfAStandInCall> {
  /**
   The prefix the run's driver gave this run for a unit whose caller named none, when it gave one.
   */
  const unitPrefix = environment[UNIT_PREFIX_VARIABLE];
  /**
   What the guard decides about these words.
   */
  const decision = decisionOfACallToTheSystemManager({
    program,
    words,
    // Only a possible libvirt start needs the physical memory reading.
    // Derive the ceiling again here. The caller supplies no trusted value.
    ...(((program === 'systemd-run') && words.includes(SESSION_DAEMON_UNIT_OPTION,))
      ? { sessionMemoryMax: await sessionDaemonMemoryMax(), }
      : {}),
    ...(((unitPrefix === undefined) || (unitPrefix === ''))
      ? {}
      : {
        unitNaming: { newUnitName: function nameThisUnit(): string {
          return newUnitNameOf({ prefix: unitPrefix, },);
        }, },
      }),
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
  if ((decision.startedUnit !== undefined) && (!isSharedLibvirtService(decision.startedUnit,))) {
    /**
     What recording this call's unit left, when it left a problem.
     */
    const recorded = await withTheUnitNoted({
      unit: decision.startedUnit,
      environment,
    },);
    if (recorded.problem !== undefined) {
      /**
       The words of the call, as the decision named them.
       */
      const { runs, } = decision;
      /**
       The call as written, for the sentence that refuses it.
       */
      const written = runs.join(' ',);
      return {
        refused: await withTheRefusalNoted({
          refused: `\`${written}\` is refused, and nothing was sent: ${recorded.problem}, so the driver could not end this unit when the run ends.`,
          words,
          program,
          environment,
        },),
      };
    }
  }
  /**
   The words the tool is handed, with the tool's path as its own name.
   */
  const handed = {
    file: realTool.path,
    words: decision.runs,
    environment,
  };
  if (becomes === undefined) {
    becomeTheRealTool(handed,);
  }
  else {
    becomes(handed,);
  }
  return { ran: realTool.path, };
}

//endregion Running the call
