/**
 Reads every `rm` one Bash tool call would run that names its paths at run time.
 
 The command text answers for itself,
 and each script file the command reads from disk is read as a file so its
 findings name their line.
 A file that cannot be read gives no finding and logs why at debug level,
 because a throwing guard would fail every Bash call.
 A file larger than {@link GUARD_FILE_READ_MAX_BYTES} gives no finding either,
 because its text is not read:
 one line names the file, its size and the bound.
 
 @module
 */

import { homedir, } from 'node:os';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  type GuardFileRead,
  pastTheGuardReadBoundNote,
  readGuardFileText,
} from './guard-file-read.ts';
import {
  findLiteralRmPaths,
  findLiteralRmPathsInScriptFile,
} from './literal-rm-paths.ts';
import type { LiteralRmPathFinding, } from './literal-rm-path-finding.ts';
import {
  type ScriptFileCandidate,
  scriptFilesACommandRuns,
} from './script-files-a-command-runs.ts';
import { isShellScriptFile, } from './shell-script-file.ts';

//region Logging

/**
 Logger root for the literal-`rm`-path guard.
 */
const parentLogger = tagged({ tag: 'literal-rm-paths', },);

//endregion Logging

//region File reads

/**
 Reads one script file the command runs, and reports what stopped the read.
 
 @param path - absolute path of the file
 
 @returns the file's whole text, or that it is missing, unreadable or past the read bound
 
 @example
 ```ts
 await scriptFileTextOrNone('/repo/clean.sh');
 ```
 */
async function scriptFileTextOrNone(path: string,): Promise<GuardFileRead> {
  /**
   What reading the file found.
   */
  const read = await readGuardFileText({ path, },);
  if (read.outcome === 'past-the-read-bound') {
    /**
     Function-tagged logger reporting a script the guard reads no part of.
     */
    const innerLogger = tagged({
      tag: scriptFileTextOrNone.name,
      l: parentLogger,
    },);
    innerLogger.warn(pastTheGuardReadBoundNote({
      path,
      fileBytes: read.fileBytes,
    },),);
    return read;
  }
  if (read.outcome !== 'unreadable')
    return read;
  /**
   Function-tagged logger reporting a script the guard could not read.
   */
  const innerLogger = tagged({
    tag: scriptFileTextOrNone.name,
    l: parentLogger,
  },);
  innerLogger.debug(
    `script file not read, no finding from it: ${path}: ${caughtValueText(read.cause,)}`,
  );
  return read;
}

//endregion File reads

//region Public reads

/**
 Reads every deletion a Bash tool call would run that breaks the literal-path rule.
 
 @param command - shell source from an agent harness Bash tool input
 
 @param cwd - working directory the command runs in
 
 @param homeFolder - the account's home folder, defaulting to this process's
 
 @returns one finding per offending command and word
 
 @example
 ```ts
 await findLiteralRmPathsInCommand({ command: 'bash clean.sh', cwd: '/repo' });
 ```
 */
async function findLiteralRmPathsInCommand({
  command,
  cwd,
  homeFolder = homedir(),
}: {
  readonly command: string;
  readonly cwd: string;
  readonly homeFolder?: string;
},): Promise<readonly LiteralRmPathFinding[]> {
  /**
   Candidates the command names, each read once.
   */
  const candidates = scriptFilesACommandRuns({
    command,
    cwd,
  },);
  /**
   Findings from the command text and from every script file it reads.
   */
  return [
    ...findLiteralRmPaths({
      source: command,
      homeFolder,
    },),
    ...(await Promise.all(candidates
      .map(function scriptFileFindings(candidate,): Promise<readonly LiteralRmPathFinding[]> {
        return findingsOfScriptFile({
          candidate,
          homeFolder,
        },);
      },)))
      .flat(),
  ];
}

/**
 Reads one candidate script file and reports the findings it holds.
 
 @param candidate - file the command names
 
 @param homeFolder - the account's home folder the script's targets are judged against
 
 @returns findings of that file, empty when it is unreadable, past the read bound, or no shell script
 
 @example
 ```ts
 await findingsOfScriptFile({ candidate: { path: '/repo/clean.sh', shellReadsIt: true }, homeFolder: '/home/user' });
 ```
 */
async function findingsOfScriptFile({
  candidate,
  homeFolder,
}: {
  readonly candidate: ScriptFileCandidate;
  readonly homeFolder: string;
},): Promise<readonly LiteralRmPathFinding[]> {
  /**
   Read of the script file, absent when it is missing, unreadable or past the read bound.
   */
  const read = await scriptFileTextOrNone(candidate.path,);
  if (read.outcome !== 'read-whole')
    return [];
  /**
   Text of the script file.
   */
  const {text} = read;
  /**
   Whether a shell reads this file, which the command's own words or its first line settles.
   */
  const shellReadsIt = candidate.shellReadsIt
    || isShellScriptFile({
      path: candidate.path,
      text,
    },);
  if (!shellReadsIt)
    return [];
  return findLiteralRmPathsInScriptFile({
    path: candidate.path,
    source: text,
    homeFolder,
  },);
}

//endregion Public reads

export { findLiteralRmPathsInCommand, };
