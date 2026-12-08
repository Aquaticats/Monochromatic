/**
 The run folder an option's value names, read under the runs folder so that one folder has two spellings and every other value is
 refused.

 `--session-of` takes a finished run's folder. The value is read the way a name is read under the runs folder: an absolute path
 stands as itself, and a relative one is read under the runs folder. The folder's own name (`copy-route-4`) and its path
 (`/home/user/temp/agent/pi-runs/copy-route-4`), either of them ending with a separator or not, name the same folder. A value that
 names a folder below a run folder, a folder beside the runs folder, the runs folder itself, or nothing at all names no run folder,
 and is refused before anything is made.

 Reading it under the runs folder is what keeps the same text naming the same folder wherever the command was started: a value read
 from the caller's working folder would name one folder from the checkout and another from a shell somewhere else, and no reader of
 a batch list could tell which was meant.

 @module
 */

import {
  basename,
  dirname,
  resolve,
} from 'node:path';
import { isDigitsOnly, } from './text-of-an-option.ts';

/**
 What a caller needs to refuse one value: the value it read, the option it came from, the folder it is read under, the run the value
 was given for, and the error its own command answers with.

 A command line error carries the usage of the command that read it, so the caller says how to build that error rather than this
 module knowing about either command.
 */
export type RunFolderOfAnOptionValue = {
  /**
   The value as the command line gave it.
   */
  readonly value: string;

  /**
   The option, with its equals sign, so the refusal names the words a reader has to change.
   */
  readonly option: string;

  /**
   The folder the runs live in, which the value is read under.
   */
  readonly runsFolder: string;

  /**
   The run the value was given for, when the command line named one.
   */
  readonly runName?: string;

  /**
   Builds the error this command answers a refused option with.
   */
  readonly errorOf: (message: string) => Error;
};

/**
 Says what a value that names no run folder is refused with: the value, the option it came from, that nothing was started for the
 run, and the two forms the option reads.

 The value stands as JSON writes it, so a value holding a quote or a newline stays on the one line the whole refusal is.

 @param value - the value as the command line gave it

 @param option - the option, with its equals sign

 @param runsFolder - the folder the runs live in

 @param runName - the run the value was given for, when the command line named one

 @returns the refusal, as one line

 @example
 ```ts
 const text = refusalTextOf({ value: '/elsewhere/a-1', option: '--session-of=', runsFolder: '/runs', runName: 'a-2', },);
 ```
 */
function refusalTextOf({
  value,
  option,
  runsFolder,
  runName,
}: {
  readonly value: string;
  readonly option: string;
  readonly runsFolder: string;
  readonly runName?: string;
}): string {
  /**
   That nothing was made, said for a command line that named a run and for one that named none.
   */
  const started = (runName === undefined)
    ? 'nothing was started'
    : `the run ${runName} was not started`;
  return `${option}${JSON.stringify(value,)} names no run folder, so ${started}: give a run folder's name, or a path inside ${runsFolder}.`;
}

/**
 Reads the run folder an option's value names.

 @param value - the value as the command line gave it

 @param option - the option, with its equals sign

 @param runsFolder - the folder the runs live in, which the value is read under

 @param runName - the run the value was given for, when the command line named one

 @param errorOf - builds the error this command answers a refused option with

 @returns the run folder's own name, of the one segment the runs folder holds it by

 @throws the error the caller builds, when the value names no folder the runs folder holds

 @example
 ```ts
 const runFolder = runFolderOfAnOptionValue({ value: '/runs/a-1', option: '--session-of=', runsFolder: '/runs', errorOf: Error, },);
 ```
 */
export function runFolderOfAnOptionValue({
  value,
  option,
  runsFolder,
  runName,
  errorOf,
}: RunFolderOfAnOptionValue,): string {
  /**
   The runs folder as an absolute path, which the value is read under and compared with.
   */
  const runs = resolve(runsFolder,);
  /**
   The folder the value names, with every `..` and separator settled. An absolute value stands as itself, so this is the one step
   that reads both spellings.
   */
  const named = resolve(
    runs,
    value,
  );
  if (dirname(named,) !== runs) {
    throw errorOf(refusalTextOf({
      value,
      option,
      runsFolder,
      ...((runName === undefined) ? {} : { runName, }),
    },),);
  }
  return basename(named,);
}

/**
 Reads the round a run folder belongs to, which is the name its unit carries.

 Every run folder is the round's name, a dash, and the number of that run, so the round's name is what the folder's own name leaves
 before its last dash and its digits. A folder whose name ends in no number is the round's whole name.

 @param runFolder - the run folder's own name

 @returns the round's name, which with `pi-` and `.service` around it is the unit's name

 @example
 ```ts
 const round = roundNameOfRunFolder({ runFolder: 'copy-route-4', },);
 ```
 */
export function roundNameOfRunFolder({ runFolder, }: { readonly runFolder: string },): string {
  /**
   Where the number a run folder ends with begins.
   */
  const lastDash = runFolder.lastIndexOf('-',);
  if (lastDash <= 0) {
    return runFolder;
  }
  return isDigitsOnly(runFolder.slice(lastDash + 1,))
    ? runFolder.slice(
      0,
      lastDash,
    )
    : runFolder;
}
