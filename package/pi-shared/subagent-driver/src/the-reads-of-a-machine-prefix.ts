/**
 The two places a machine prefix is read from: every prompt under the runs folder, and every label of `origin/main`'s tree.

 The rule these reads serve is quoted in `the-next-free-machine-prefix.ts`, which walks the series they keep a prefix out of. A read
 that could not be made is a stop that names what was read and what could not be, and never "no label of that prefix": on
 2026-12-02 the session handed a round `xb` while `main` printed it as its own example label, and a scan then read `main`'s example
 as a standing machine's name (`doc/handover/cli-git-rust-implementation.md`).

 @module
 */

import type { Dirent, } from 'node:fs';
import { readdir, } from 'node:fs/promises';
import { join, } from 'node:path';
import { MILLISECONDS_PER_SECOND, } from './driver-constants.ts';
import { errorCodeOf, } from './error-code-of.ts';
import {
  GIT_ENVIRONMENT,
  GIT_TIMEOUT_SECONDS,
} from './git-command.ts';
import { readOrdinaryFile, } from './read-ordinary-file.ts';
import type { RunCommand, } from './run-command.ts';
import {
  type LabelsRead,
  MachinePrefixUnreadableError,
  LABEL_REGEXP_TEXT,
  PROMPT_FILE_ENDING,
  type PromptsRead,
  prefixesOfAPrompt,
  prefixesOfTreeLabels,
} from './the-next-free-machine-prefix.ts';

//region The read of the prompts under the runs folder

/**
 Lists a folder the prompts are read from, keeping the reason a folder nobody could list was not read.

 @param folder - the folder to list

 @returns its entries

 @throws MachinePrefixUnreadableError when the folder could not be listed, which names the folder and what the operating system
 answered

 @example
 ```ts
 const entries = await entriesOfRunsFolder('/home/a/temp/agent/pi-runs',);
 ```
 */
async function entriesOfRunsFolder(folder: string,): Promise<readonly Dirent[]> {
  try {
    return await readdir(
      folder,
      { withFileTypes: true, },
    );
  }
  catch (caught) {
    throw new MachinePrefixUnreadableError(
      `the prompts under the runs folder ${folder} could not be read: ${String(caught,)}. Name the folder a run's prompts are in with --runs-folder, and check that it is the runs folder this machine writes them into.`,
      { cause: caught, },
    );
  }
}

/**
 What reading one prompt answered.
 */
type PromptRead = {
  /**
   Every prefix the prompt named, absent when the file was gone by the time it was opened.
   */
  readonly prefixes?: ReadonlySet<string>;
};

/**
 Reads one prompt, or says that it names nothing because it is not there any more.

 @param file - the prompt's path

 @returns the prefixes the prompt names, or nothing when the file is gone

 @throws MachinePrefixUnreadableError when the file is there and cannot be read

 @example
 ```ts
 const read = await prefixesOfOnePrompt('/runs/a-round-prompt.md',);
 ```
 */
async function prefixesOfOnePrompt(file: string,): Promise<PromptRead> {
  try {
    /**
     The prompt's text.
     */
    const text = await readOrdinaryFile(file,);
    return { prefixes: prefixesOfAPrompt(text,), };
  }
  catch (caught) {
    if (errorCodeOf(caught,) === 'ENOENT') {
      // The file is not there any more, so it names nothing: a prompt that is gone is not a prompt that could not be read.
      return {};
    }
    throw new MachinePrefixUnreadableError(
      `the prompt ${file} could not be read, so the prefix it may name is unknown: ${String(caught,)}. Mend that file's permissions, or move it out of the runs folder.`,
      { cause: caught, },
    );
  }
}

/**
 Reads every prompt of a runs folder, and every prefix one of them names.

 A prompt that is gone by the time it is opened names no prefix and is no stop: it is not there, which is not the same as a runs
 folder that could not be read. A prompt that is there and cannot be read is a stop, because it may name the prefix the walk must
 skip.

 @param folder - the folder the driver writes its prompts and its run folders into

 @returns how many prompts were read, and every prefix one named

 @throws MachinePrefixUnreadableError when the folder could not be listed, or a prompt in it could not be read

 @example
 ```ts
 const read = await prefixesInTheRunsFolder('/home/a/temp/agent/pi-runs',);
 ```
 */
export async function prefixesInTheRunsFolder(folder: string,): Promise<PromptsRead> {
  /**
   The entries the runs folder holds.
   */
  const entries = await entriesOfRunsFolder(folder,);
  /**
   The prompt files, which are the entries a prompt's name and a file both mark.
   */
  const promptFiles = entries
    .filter(function isAPrompt(entry,) {
      // A run folder whose name ends the way a prompt's does holds no text, and a prompt is the file.
      if (entry.isDirectory()) {
        return false;
      }
      return entry.name
        .endsWith(PROMPT_FILE_ENDING,);
    },)
    .map(function fileOf(entry,) {
      return join(
        folder,
        entry.name,
      );
    },);
  /**
   What each prompt answered: the prefixes it named, or nothing when it was gone by the time it was opened.
   */
  const reads = await Promise.all(promptFiles.map(async function readOne(file,) {
    return await prefixesOfOnePrompt(file,);
  },),);
  /**
   Every prefix any prompt named.
   */
  const prefixes = new Set<string>();
  for (const read of reads) {
    if (read.prefixes === undefined) {
      continue;
    }
    for (const prefix of read.prefixes) {
      prefixes.add(prefix,);
    }
  }
  return {
    prompts: reads
      .filter(function wasRead(read,) {
        return read.prefixes !== undefined;
      },)
      .length,
    prefixes,
  };
}

//endregion The read of the prompts under the runs folder

//region The read of the labels of origin/main's tree

/**
 Says what one question of git printed, or stops with a line naming what was read and what could not be.

 @param answered - what git answered

 @param where - the question, as the stop names it

 @param whatFailed - what is being read, for the stop that says it could not be

 @returns what git printed on its standard output

 @throws MachinePrefixUnreadableError when the question never ran to an exit, or printed anything on its error stream

 @example
 ```ts
 const printed = printedOrStop({ answered, where: 'git rev-parse --verify --quiet origin/main in /repo', whatFailed: 'origin/main' },);
 ```
 */
function printedOrStop({
  answered,
  where,
  whatFailed,
}: {
  readonly answered: Awaited<ReturnType<RunCommand>>;
  readonly where: string;
  readonly whatFailed: string;
},): string {
  if (answered.problem !== undefined) {
    throw new MachinePrefixUnreadableError(
      `${whatFailed} could not be read: ${where} never ran to an exit (${answered.problem}). Check that git is on this PATH and that the folder it was asked in is a checkout.`,
    );
  }
  /**
   What git said on its error stream, trimmed, so the stop quotes what git complained about.
   */
  const complained = answered.stderr
    .trim();
  if (complained !== '') {
    throw new MachinePrefixUnreadableError(
      `${whatFailed} could not be read: ${where} said "${complained}" and ended with status ${String(answered.status,)}. Mend what that line names, then run this command again.`,
    );
  }
  return answered.stdout;
}

/**
 Reads every prefix a label of `origin/main`'s tree holds.

 The tree is read whole and with no pathspec: a label stands in `AGENTS.md` or under `.agents/` as easily as under `package/`, and
 the session's own helper read only `package` and `doc`, which is narrower than the rule it serves. `git grep` answers `1` both for
 a tree with no label and for a path it cannot use, so this gives no pathspec, checks `origin/main` first, and reads anything on
 either stream as a stop.

 @param run - how a command is run, which a test replaces with a stand-in git

 @param checkoutFolder - the checkout git is asked in, which must be its root

 @returns every prefix a label of the tree holds

 @throws MachinePrefixUnreadableError when `origin/main` is not there, or the read ended with any other status or complained

 @example
 ```ts
 const read = await prefixesInTheTreeOfMain({ run: runCommandWithChildProcess, checkoutFolder: '/repo', },);
 ```
 */
export async function prefixesInTheTreeOfMain({
  run,
  checkoutFolder,
}: {
  readonly run: RunCommand;
  readonly checkoutFolder: string;
},): Promise<LabelsRead> {
  /**
   What git answered when asked whether the branch is there.
   */
  const verified = await run({
    command: 'git',
    words: [
      'rev-parse',
      '--verify',
      '--quiet',
      'origin/main',
    ],
    folder: checkoutFolder,
    environment: GIT_ENVIRONMENT,
    timeoutMilliseconds: GIT_TIMEOUT_SECONDS * MILLISECONDS_PER_SECOND,
  },);
  printedOrStop({
    answered: verified,
    where: `git rev-parse --verify --quiet origin/main in ${checkoutFolder}`,
    whatFailed: "the branch origin/main of this checkout's tree",
  },);
  if (verified.status !== 0) {
    throw new MachinePrefixUnreadableError(
      `the branch origin/main of this checkout's tree could not be read: git rev-parse --verify --quiet origin/main in ${checkoutFolder} ended with status ${String(verified.status,)}. Fetch it with plain git (git fetch origin), then run this command again.`,
    );
  }
  /**
   What git answered when asked for the labels of the tree.
   */
  const grepped = await run({
    command: 'git',
    words: [
      'grep',
      '--extended-regexp',
      LABEL_REGEXP_TEXT,
      'origin/main',
    ],
    folder: checkoutFolder,
    environment: GIT_ENVIRONMENT,
    timeoutMilliseconds: GIT_TIMEOUT_SECONDS * MILLISECONDS_PER_SECOND,
  },);
  /**
   What the read printed, which the stop above refuses rather than hands over when the read failed.
   */
  const printed = printedOrStop({
    answered: grepped,
    where: `git grep --extended-regexp ${LABEL_REGEXP_TEXT} origin/main in ${checkoutFolder}`,
    whatFailed: "the labels of origin/main's tree",
  },);
  // Status 1 is the good case as much as 0 is: git answers it for a tree with no label at all, and a read that could not be made
  // has already stopped this one above, either on its status or on what it complained about.
  if ((grepped.status !== 0) && (grepped.status !== 1)) {
    throw new MachinePrefixUnreadableError(
      `the labels of origin/main's tree could not be read: git grep --extended-regexp ${LABEL_REGEXP_TEXT} origin/main in ${checkoutFolder} ended with status ${String(grepped.status,)}, which is neither a tree with labels (0) nor a tree without one (1), so no prefix is handed out.`,
    );
  }
  return { prefixes: prefixesOfTreeLabels(printed,), };
}

//endregion The read of the labels of origin/main's tree
