/**
 How long each unit test file of a package took on a GitHub-hosted runner, which divides a package too long for one part
 over several parts.

 The two `package/mvm/cli` figures are the slowest files measured on GitHub's four-processor runners on 2026-12-25, quoted
 from the package's owning session's measurements in job 160061127082 and a run of the whole package: 324 s for
 `src/an-update-renews-the-cachyos-images.unit.test.ts` and 320 s for `src/run-commit.unit.test.ts`. Every other file has
 no measured time yet and counts as the average file of its package, so no list of files has to be kept.

 Each `package-tests` job log carries a `unit test file passed: <name> after <N> s` or `unit test file failed: <name>
 after <N> s` line for every unit test file it ran, under the `::group::<folder> (...)` line of its package. A time table
 is renewed without a person choosing numbers by parsing one such log with {@link fileTimesFromJobLog}; the program
 `ci-push-checks-tested-package-file-times-from-log.ts` prints the merged table as JSON for this file.

 @module
 */

import measured from './ci-push-checks-tested-package-file-times.data.json' with { type: 'json', };
import {
  NOTHING_FOUND,
  present,
  type Absence,
} from './ci-push-checks-types.ts';

/**
 One file's time read from a job's log.
 */
export type JobLogFileTime = {
  /**
   The package folder the log group named.
   */
  readonly folder: string;
  /**
   The test file, relative to its package folder.
   */
  readonly file: string;
  /**
   The time the file took, in milliseconds.
   */
  readonly milliseconds: number;
};

//region Reading the table

/**
 Whether a parsed JSON value is a table of file names to milliseconds.

 @param value - the parsed JSON value

 @returns whether every entry of the object is a number
 */
function isFileTimeTable(value: unknown,): value is Readonly<Record<string, number>> {
  if (((typeof value) !== 'object') || (value === null)) return false;
  return Object.values(value,)
    .every(function isMilliseconds(time: unknown,): boolean {
      return (typeof time) === 'number';
    },);
}

/**
 The measured file times, by package folder and by file relative to that folder.
 */
export const TESTED_PACKAGE_FILE_MILLISECONDS: ReadonlyMap<string, ReadonlyMap<string, number>> = new Map(
  Object.entries(measured,)
    .map(function entryOf([
      folder,
      files,
    ]: readonly [
      string,
      unknown
    ],): readonly [
      string,
      ReadonlyMap<string, number>
    ] {
      if (!isFileTimeTable(files,)) throw new Error(`package ${folder} has file times that are not numbers`,);
      return [
        folder,
        new Map(Object.entries(files,),),
      ];
    },),
);

//endregion Reading the table

//region Renewing the table from a job log

/**
 The mark before a group line's package folder.
 */
const GROUP_MARK = '::group::';

/**
 What stands between a file name and its time in the line the discovery program prints for a file.
 */
const TIME_MARK = ' after ';

/**
 What ends the seconds of that line.
 */
const SECONDS_END_MARK = ' s';

/**
 How many milliseconds one second holds.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 The file and seconds text a `unit test file passed:` or `unit test file failed:` line holds, or nothing for another
 line.

 @param line - one line of the job log

 @returns the file name and its whole seconds, or nothing

 @example
 ```ts
 fileTimeTextOfLine('unit test file passed: src/a.unit.test.ts after 12 s'); // present({ file: 'src/a.unit.test.ts', seconds: 12 })
 ```
 */
export function fileTimeTextOfLine(line: string,): Absence<{
  readonly file: string;
  readonly seconds: number;
}> {
  /**
   The prefix of the line for a file that passed or failed.
   */
  const prefix = line.startsWith('unit test file passed: ',)
    ? 'unit test file passed: '
    : line.startsWith('unit test file failed: ',)
      ? 'unit test file failed: '
      : '';
  if (prefix === '') return NOTHING_FOUND;
  /**
   Where the file's time begins in the line.
   */
  const at = line.indexOf(
    TIME_MARK,
    prefix.length,
  );
  if (at === (-1)) return NOTHING_FOUND;
  /**
   The file name the line names.
   */
  const file = line.slice(
    prefix.length,
    at,
  );
  /**
   The text after the time mark, up to the end of the seconds.
   */
  const rest = line.slice(at + TIME_MARK.length,);
  /**
   Where the seconds end in that text.
   */
  const end = rest.indexOf(SECONDS_END_MARK,);
  if (end <= 0) return NOTHING_FOUND;
  /**
   The seconds text the line holds.
   */
  const secondsText = rest.slice(
    0,
    end,
  );
  if (secondsText === '') return NOTHING_FOUND;
  for (let position = 0; position < secondsText.length; position += 1) {
    /**
     The character at this position.
     */
    const character = secondsText.charAt(position,);
    if ((character < '0') || (character > '9')) return NOTHING_FOUND;
  }
  /**
   The seconds the line states.
   */
  const seconds = Number(secondsText,);
  if (!Number.isSafeInteger(seconds,)) return NOTHING_FOUND;
  return present({
    file,
    seconds,
  },);
}

/**
 Every file time one job log holds, in the order the log names them.

 A line names its file relative to its package, or from the repository root when the check started the discovery program
 from the root for a part of a package, in which case the line begins with the folder of the group it stands in.

 @param text - the job log's text

 @returns each file's time, one entry per line

 @example
 ```ts
 fileTimesFromJobLog({ text: '::group::package/a/core (1 of 1)\nunit test file passed: src/a.unit.test.ts after 12 s\n' });
 ```
 */
export function fileTimesFromJobLog({ text, }: { readonly text: string; },): readonly JobLogFileTime[] {
  /**
   The folder of the package group being read.
   */
  let folder = '';
  /**
   The times found so far.
   */
  const times: JobLogFileTime[] = [];
  for (const line of text.split('\n',)) {
    if (line === '::endgroup::') {
      folder = '';
      continue;
    }
    if (line.startsWith(GROUP_MARK,)) {
      /**
       What follows the group mark, whose first space-separated word is the folder.
       */
      const rest = line.slice(GROUP_MARK.length,);
      /**
       Where the folder ends in that text.
       */
      const spaceAt = rest.indexOf(' ',);
      folder = spaceAt === (-1) ? rest : rest.slice(
        0,
        spaceAt,
      );
      continue;
    }
    /**
     The file and seconds the line names.
     */
    const named = fileTimeTextOfLine(line,);
    if (!named.present) continue;
    if (!folder.startsWith('package/',)) continue;
    /**
     The file relative to its package folder.
     */
    let { file, } = named.value;
    if (file.startsWith(`${folder}/`,)) file = file.slice(folder.length + 1,);
    times.push({
      folder,
      file,
      milliseconds: named.value
        .seconds
        * MILLISECONDS_PER_SECOND,
    },);
  }
  return times;
}

/**
 The time table with the times of one job log written over it, each later line replacing an earlier one.

 @param previous - the table to renew

 @param times - the times the log named, in the order it named them

 @returns the renewed table

 @example
 ```ts
 renewedFileTimesOf({ previous: TESTED_PACKAGE_FILE_MILLISECONDS, times: [] });
 ```
 */
export function renewedFileTimesOf({
  previous,
  times,
}: {
  readonly previous: ReadonlyMap<string, ReadonlyMap<string, number>>;
  readonly times: readonly JobLogFileTime[];
},): ReadonlyMap<string, ReadonlyMap<string, number>> {
  /**
   Each folder's files, copied so the table given is left as it was.
   */
  const renewed = new Map<string, Map<string, number>>();
  for (const [folder, files,] of previous) {
    renewed.set(
      folder,
      new Map(files,),
    );
  }
  for (const time of times) {
    /**
     The folder's own table, made when this is its first time.
     */
    let files = renewed.get(time.folder,);
    if (files === undefined) {
      files = new Map();
      renewed.set(
        time.folder,
        files,
      );
    }
    files.set(
      time.file,
      time.milliseconds,
    );
  }
  return renewed;
}

/**
 The times of one job log as a table a test can read.

 @param times - the times a log named

 @returns the table by folder and file

 @example
 ```ts
 fileTimesOfLogTimes([{ folder: 'package/a/core', file: 'src/a.unit.test.ts', milliseconds: 1_000 }]);
 ```
 */
export function fileTimesOfLogTimes(times: readonly JobLogFileTime[],): ReadonlyMap<string, ReadonlyMap<string, number>> {
  /**
   The table being filled.
   */
  const table = new Map<string, Map<string, number>>();
  for (const time of times) {
    /**
     The folder's files, made at its first time.
     */
    let files = table.get(time.folder,);
    if (files === undefined) {
      files = new Map();
      table.set(
        time.folder,
        files,
      );
    }
    files.set(
      time.file,
      time.milliseconds,
    );
  }
  return table;
}

//endregion Renewing the table from a job log
