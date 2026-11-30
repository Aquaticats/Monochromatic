/**
 Arming the system-manager guard of one run: the folder of links it puts first on the run's `PATH`, the shell those links point at,
 the variables that hand each stand-in the real tool, and the file a refused call is noted in.

 A rule a run can break by a slip in its own script is not a guard. The rule every brief carries tells a run to say `--user`, and on
 2026-11-29 a round's own script did say it: the program name in front of those words is what reached the system manager. So the
 guard is a program, not a sentence: the links here are what a typed command and a program the run wrote both reach, because both
 resolve the tool's name on the `PATH` this run is handed.

 The folder stands in front of two kinds of name. `systemctl` and `systemd-run` are read word by word, so a call that asks this
 account's own manager runs and every other one is refused. `reboot`, `poweroff`, `halt` and `shutdown` are the names this machine
 links to `systemctl` (`ls -l /usr/bin/reboot`), and each of them only ends the machine, so a link of that name refuses every word it
 is given and needs no real tool behind it.

 Each link points at the shell `the-call-a-stand-in-passes-on.ts` writes into this folder, and that shell runs the entry beside the
 driver to ask what the call comes to. A Node process cannot keep a call's words as the bytes it was given nor its standard
 descriptors as its caller set them, so the process that becomes the real tool is the shell, and the entry is its child.

 Where the limit lies is the absolute path: `/usr/bin/systemctl` and `/usr/bin/reboot` name the real tools and skip this folder, and a
 program which hands its own child a `PATH` without this folder in front does the same. That is stated in `doc/planning/` with the
 polkit rule that would cover it, and in the package's README.

 @module
 */

import {
  access,
  constants as fileConstants,
  chmod,
  mkdir,
  rm,
  symlink,
} from 'node:fs/promises';
import {
  delimiter,
  join,
} from 'node:path';
import {
  REAL_TOOL_VARIABLE_OF,
  CALLS_REFUSED_FILE_NAME,
  CALLS_REFUSED_VARIABLE,
  LINK_NAMES_OF_THE_GUARD,
  STAND_IN_ENTRY_NAME,
  STAND_IN_FOLDER_NAME,
  STAND_IN_PROGRAMS,
  type AProgramTheGuardStandsInFor,
} from './names-of-the-stand-ins.ts';
import type { PiRecord, } from './driver-types.ts';
import { errorCodeOf, } from './error-code-of.ts';
import type { SystemManagerProgram } from './reading-the-words-of-a-call-to-the-system-manager.ts';
import { siblingCommandEntry, } from './sibling-command-entry.ts';
import { writeThePassesTheCallOnScript, } from './the-call-a-stand-in-passes-on.ts';

//region Constants

/**
 The folders a stand-in's real tool is looked for in when this run's `PATH` names none, which is where a shell finds the real tools.
 */
export const FOLDERS_THE_REAL_TOOLS_ARE_IN: readonly string[] = [
  '/usr/bin',
  '/bin',
];

/**
 The codes the operating system answers a path that cannot be run, which is the answer a search moves past rather than reports.
 */
const CODES_OF_A_PATH_THAT_CANNOT_BE_RUN: ReadonlySet<string> = new Set([
  'EACCES',
  'ELOOP',
  'ENOENT',
  'ENOTDIR',
  'EPERM',
],);

/**
 What the folder of links is made with: only this account may read it, so another account cannot put a link of its own in front of a
 run's tools.
 */
const FOLDER_MODE = 0o700;

//endregion Constants

//region Types

/**
 Where the real tool is, or that this run holds none.
 */
export type WhereARealToolIs =
  | { readonly path: string }
    | { readonly nowhere: true };

/**
 One path a program could be reached at, and whether a shell could run it.
 */
type ACandidateReached = {
  readonly candidate: string;
  readonly runnable: boolean;
};

/**
 One stand-in as arming it left it: the program it answers, and where the real tool is, when arming found it.
 */
type AProgramArmed = {
  readonly program: SystemManagerProgram;
  readonly realTool: WhereARealToolIs;
};

/**
 What arming the guard of one run produced.
 */
export type ArmingOfTheStandIns = {
  /**
   The folder of links, which is first on the `PATH` this run's Pi and its commands get.
   */
  readonly folder: string;

  /**
   The links' names, in the order they were made.
   */
  readonly links: readonly AProgramTheGuardStandsInFor[];

  /**
   The file a refused call is noted in.
   */
  readonly refusalsFile: string;

  /**
   The variables added to Pi's environment: the `PATH` with the folder first, the real tools' paths, and the refusals file.
   */
  readonly environment: Readonly<Record<string, string>>;
};

//endregion Types

//region The path a program is found on

/**
 Says whether a path is a file this account may run.

 @param path - the path to look at

 @returns whether it can be run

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
    // A tool that is not there in this folder is what the search moves past; any other answer is a search that cannot go on.
    if (CODES_OF_A_PATH_THAT_CANNOT_BE_RUN.has(errorCodeOf(error,),)) {
      return false;
    }
    throw error;
  }
}

/**
 Finds the real tool a stand-in hands its calls to.

 The stand-in's own folder is not searched: a search that reached a link of this guard would hand the call back to the guard. The
 folder of links is left out by name, and each other candidate is taken as the real tool because the run's own `PATH` holds no other
 link this package made.

 @param program - the tool to find

 @param pathOfTheRun - the `PATH` this run would have without the guard, which is where the tool is looked for

 @param guardFolder - the folder this guard puts first on the run's `PATH`

 @param foldersAShellLooksIn - the folders searched after the run's own `PATH`, defaulting to where a shell looks, and named by a
 test so that a fixture needs no host installation

 @returns the tool's path, or that this run's `PATH` and the folders a shell looks in hold none

 @example
 ```ts
 const found = await realToolPathOf({ program: 'systemctl', pathOfTheRun: '/usr/bin:/bin', guardFolder: '/run/bin' });
 ```
 */
export async function realToolPathOf({
  program,
  pathOfTheRun,
  guardFolder,
  foldersAShellLooksIn = FOLDERS_THE_REAL_TOOLS_ARE_IN,
}: {
  readonly program: SystemManagerProgram;
  readonly pathOfTheRun: string;
  readonly guardFolder: string;
  readonly foldersAShellLooksIn?: readonly string[];
},): Promise<WhereARealToolIs> {
  /**
   The folders this run's `PATH` names, then the ones a shell would look in.
   */
  const folders = pathOfTheRun.split(delimiter,)
    .filter(function named(folder,) {
      return (folder !== '') && (folder !== guardFolder);
    },);
  /**
   Every path this run could reach the tool at, in the order a shell would try them.
   */
  const candidates = [
    ...folders,
    ...foldersAShellLooksIn,
  ].map(function inThisFolder(folder,) {
    return join(
      folder,
      program,
    );
  },);
  /**
   Each candidate and whether it can be run, in the order a shell would try them.
   */
  const tried = await Promise.all(candidates.map(async function readOne(candidate,): Promise<ACandidateReached> {
    return {
      candidate,
      runnable: await isRunnable(candidate,),
    };
  },),);
  /**
   The first candidate that can be run.
   */
  const first = tried.find(function runnableOne(one,) {
    return one.runnable;
  },);
  return (first === undefined) ? { nowhere: true, } : { path: first.candidate, };
}

//endregion The path a program is found on

//region Arming

/**
 Makes the links, reads the real tools' paths, and builds the environment a run's Pi is handed.

 Every link is removed before it is made, so a start that runs twice over one run folder leaves the links it needs rather than an
 error, and a run folder the driver refused to reuse is never reached at all.

 @param runFolder - the folder this run writes, which holds the links and the refusals file

 @param folder - the folder the driver's own entry is in, which the stand-in's entry sits beside

 @param pathOfTheRun - the `PATH` this run would have without the guard, which the guard's folder goes in front of

 @param note - where the run's feed says which folder the links are in and which tools they hand calls to

 @param foldersAShellLooksIn - the folders searched for a real tool after the run's own `PATH`, named by a test so that a fixture
 needs no host installation

 @returns the folder, its links, the refusals file and the variables Pi's environment gains

 @throws Error when the stand-in's entry is not beside the driver's, or when either real tool cannot be found, because a run whose
 guard cannot hand a call to a tool would refuse every call it let through

 @example
 ```ts
 const arming = await armingOfTheStandIns({ runFolder: '/runs/copy-route-4', folder: import.meta.dirname, pathOfTheRun: '/usr/bin', note });
 ```
 */
export async function armingOfTheStandIns({
  runFolder,
  folder,
  pathOfTheRun,
  note,
  foldersAShellLooksIn = FOLDERS_THE_REAL_TOOLS_ARE_IN,
}: {
  readonly runFolder: string;
  readonly folder: string;
  readonly pathOfTheRun: string;
  readonly note: (entry: PiRecord,) => void;
  readonly foldersAShellLooksIn?: readonly string[];
},): Promise<ArmingOfTheStandIns> {
  /**
   The folder the links are made in.
   */
  const guardFolder = join(
    runFolder,
    STAND_IN_FOLDER_NAME,
  );
  /**
   The guard's entry, which the shell the links point at runs to ask what one call comes to.
   */
  const entry = await siblingCommandEntry({
    folder,
    command: STAND_IN_ENTRY_NAME,
  },);
  await mkdir(
    guardFolder,
    {
      recursive: true,
      mode: FOLDER_MODE,
    },
  );
  await chmod(
    guardFolder,
    FOLDER_MODE,
  );
  /**
   The shell every link points at, which is the program that becomes the real tool: it is written before the links, so no link of this
   folder is ever a name with nothing behind it.
   */
  const passOnScript = await writeThePassesTheCallOnScript({
    folder: guardFolder,
    entry,
  },);
  /**
   The links, each named for the program it answers, and each manager tool's real path, which the stand-in reads instead of searching
   a `PATH` it is first on. A name that only ends the machine needs no real tool: its link refuses every word it is given.
   */
  await Promise.all(LINK_NAMES_OF_THE_GUARD.map(async function makeOneLink(program,) {
    /**
     The link's own path.
     */
    const link = join(
      guardFolder,
      program,
    );
    await rm(
      link,
      { force: true, },
    );
    await symlink(
      passOnScript,
      link,
    );
  },),);
  /**
   Every manager client's real tool, which a call this run's guard lets through is handed to.
   */
  const prepared = await Promise.all(STAND_IN_PROGRAMS.map(async function armOne(program,): Promise<AProgramArmed> {
    return {
      program,
      realTool: await realToolPathOf({
        program,
        pathOfTheRun,
        guardFolder,
        foldersAShellLooksIn,
      },),
    };
  },),);
  /**
   A tool this run cannot reach, which is a run whose every call of that tool would have nowhere to go.
   */
  const missing = prepared.find(function nowhere(one,) {
    return 'nowhere' in one.realTool;
  },);
  if (missing !== undefined) {
    throw new Error(
      `this run's guard cannot be armed: the real \`${missing.program}\` is on neither the run's PATH (${pathOfTheRun}) nor in ${foldersAShellLooksIn.join(', ') || 'any folder a shell looks in'}, so every \`${missing.program}\` call this run let through would have nowhere to go. Nothing was started.`,
    );
  }
  /**
   Each tool's real path, which the check above has found for every program.
   */
  const realTools: Readonly<Record<string, string>> = Object.fromEntries(prepared.map(function realPathOf(one,) {
    return [
      one.program,
      ('path' in one.realTool) ? one.realTool
        .path : '',
    ] as const;
  },),);
  /**
   The variables that hand each stand-in its own tool's path.
   */
  const variablesOfRealTools: Readonly<Record<string, string>> = Object.fromEntries(prepared.map(function variableOf(one,) {
    return [
      REAL_TOOL_VARIABLE_OF[one.program],
      realTools[one.program] ?? '',
    ] as const;
  },),);
  /**
   The file a refused call is noted in.
   */
  const refusalsFile = join(
    runFolder,
    CALLS_REFUSED_FILE_NAME,
  );
  note({
    kind: 'system-manager-guard',
    folder: guardFolder,
    links: LINK_NAMES_OF_THE_GUARD,
    refusalsFile,
    realTools,
  },);
  return {
    folder: guardFolder,
    links: LINK_NAMES_OF_THE_GUARD,
    refusalsFile,
    environment: {
      PATH: `${guardFolder}${delimiter}${pathOfTheRun}`,
      [CALLS_REFUSED_VARIABLE]: refusalsFile,
      ...variablesOfRealTools,
    },
  };
}

//endregion Arming
