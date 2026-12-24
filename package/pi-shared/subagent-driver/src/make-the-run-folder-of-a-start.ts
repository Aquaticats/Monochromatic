/**
 The folder one start of a run writes into, made under a number nothing else holds.

 A run's folder is the run's own, and two starts of one name can read the runs folder at the same instant: both see the same numbers
 taken and both pick the number after them. The name is therefore settled by a directory creation that fails when the name is there
 (`mkdir` without `recursive` answers `EEXIST`), and a start that loses the number takes the next one rather than writing into another
 start's folder. With no lock and no new file, the file system's own answer is the claim.

 A caller that named the number keeps what it named: its folder is made as it always was, and the check before anything is made has
 already refused it when it holds another attempt's record.

 @module
 */

import {
  mkdir,
  readdir,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { errorCodeOf, } from './error-code-of.ts';
import { nextRunNumber, } from './next-run-number.ts';
import { entriesOrNothingIn, } from './newest-finished-run-of-a-name.ts';

/**
 The code the operating system gives a name that is already taken.
 */
const NAME_TAKEN_CODE = 'EEXIST';

/**
 Says where the folder this start would write into is, by the number the caller named or the next number no folder of this name held
 at this look.

 The number is no claim: two starts of one name read the same folder and answer the same number. The folder is claimed by
 {@link makeTheRunFolderOfAStart} once every check has passed, because a folder made before them would be a record a refused start
 leaves behind.

 @param runsFolder - the folder every run's folder goes in

 @param runName - the run's name

 @param runNumber - the number the caller named, when it named one

 @returns the folder that number names

 @example
 ```ts
 const folder = await theRunFolderOfTheNumberAStartReads({ runsFolder: '/runs', runName: 'copy-route' },);
 ```
 */
export async function theRunFolderOfTheNumberAStartReads({
  runsFolder,
  runName,
  runNumber,
}: {
  readonly runsFolder: string;
  readonly runName: string;
  readonly runNumber?: number
},): Promise<string> {
  /**
   The number this start reads, which is the caller's or one after every folder of this name.
   */
  const number = runNumber ?? nextRunNumber({
    runName,
    entries: await entriesOrNothingIn(runsFolder,),
  },);
  return join(
    runsFolder,
    `${runName}-${String(number,)}`,
  );
}

/**
 Makes the folder this start writes into, taking the next number when the one it would use is another start's.

 @param runsFolder - the folder every run's folder goes in, which is made when it is not there

 @param runName - the run's name

 @param runNumber - the number the caller named, when it named one

 @returns the number the folder took, and the folder

 @throws Error when every number this start tried is another start's

 @example
 ```ts
 const { runFolder } = await makeTheRunFolderOfAStart({ runsFolder: '/runs', runName: 'copy-route' },);
 ```
 */
export async function makeTheRunFolderOfAStart({
  runsFolder,
  runName,
  runNumber,
}: {
  readonly runsFolder: string;
  readonly runName: string;
  readonly runNumber?: number
},): Promise<{
  readonly runNumber: number;
  readonly runFolder: string
}> {
  // The folder every run's folder goes in, which this start makes when it is not there: a start given a fresh runs folder works as
  // it always did, and a name under it is still the claim below.
  await mkdir(
    runsFolder,
    { recursive: true, },
  );
  if (runNumber !== undefined) {
    /**
     The folder the caller named.
     */
    const named = join(
      runsFolder,
      `${runName}-${String(runNumber,)}`,
    );
    await mkdir(
      named,
      { recursive: true, },
    );
    return {
      runNumber,
      runFolder: named,
    };
  }
  /**
   The most numbers to try before giving up: each taken name is a folder in the runs folder, so a start that has read it once has
   that many chances behind it.
   */
  const attempts = (await readdir(runsFolder,)).length + 2;
  for (let attempt = 1; attempt <= attempts; attempt += 1) {
    /**
     The entries of the runs folder at this look, which a number another start took is only known from.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- each look is a fresh read of the folder, because the name another start took is only known from it; see doc/lint/sequential-awaits.md
    const entries = await readdir(runsFolder,);
    /**
     The number no folder of this name held at this look.
     */
    const number = nextRunNumber({
      runName,
      entries,
    },);
    /**
     The folder this attempt claims.
     */
    const claimed = join(
      runsFolder,
      `${runName}-${String(number,)}`,
    );
    try {
      // oxlint-disable-next-line eslint/no-await-in-loop -- this attempt's one directory creation, which is what the claim is; see doc/lint/sequential-awaits.md
      await mkdir(claimed,);
      return {
        runNumber: number,
        runFolder: claimed,
      };
    }
    catch (error) {
      // Another start of this name claimed that number after this look read the folder: the next look sees it and takes the one
      // after it.
      if (errorCodeOf(error,) !== NAME_TAKEN_CODE) {
        throw error;
      }
    }
  }
  throw new Error(`every number of ${String(attempts,)} for a run folder of ${runName} is another start's`,);
}
