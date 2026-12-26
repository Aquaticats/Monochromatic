/**
 How long each unit test file of a package took on a GitHub-hosted runner, which divides a package too long for one part
 over several parts.

 Every file time is in one unit, the seconds the file ran. The table was renewed from the `package-tests` job logs of the
 green run holding the merge that made the `package/mvm/cli` tests faster, and covers every file that run's log named.
 A file with no measured time gets its share of what its package's known files leave, in the same unit.
 Each `package-tests` job log carries a `unit test file passed: <name> after <N> s` line for every unit test file it
 ran; a divided package runs through the discovery program from the checkout root, so its line names the file from the
 root. `ci-push-checks-renew-measured-times.ts` renews the table each night from the newest finished whole runs of
 `main`, reading that line and nothing else beside it, and a file no run has measured keeps its time.

 @module
 */

import measured from './ci-push-checks-tested-package-file-times.data.json' with { type: 'json', };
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
