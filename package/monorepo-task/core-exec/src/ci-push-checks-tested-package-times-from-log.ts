/**
 Reading the package and unit-test-file times out of the package-tests job logs of one run.

 Only a package or part that printed `Passed` contributes: a red package or part stopped early, and its files are left
 out too. A part of a split package does not replace the whole package's time; its files do, when the whole package
 passed. A file line's time is the discovery program's whole seconds.

 @module
 */

import { fileTimeTextOfLine, } from './ci-push-checks-tested-package-file-times.data.ts';
import {
  errorTextOf,
  wholeNumberTextOf,
  type LogEntry,
} from './ci-push-checks-measured-times-log-lines.ts';

/**
 The job display-name prefix of the package tests check.
 */
const PACKAGE_TESTS_JOB_PREFIX = 'TypeScript package type checks and tests ';

/**
 One file time read inside one package group.
 */
type GroupFileTime = {
  /**
   The file relative to its package folder.
   */
  readonly file: string;
  /**
   The time the file took, in milliseconds.
   */
  readonly milliseconds: number;
};

/**
 The label of a package group, verdict or error, split into its folder and optional part.

 @param text - the label text before a verdict's ` in ` or error's colon

 @returns the folder and part, or nothing for another line

 @example
 ```ts
 packageLabelOf('package/a/core part 1/3'); // { folder: 'package/a/core', part: '1/3' }
 ```
 */
function packageLabelOf(text: string,): {
  readonly folder: string;
  readonly part: string;
} | undefined {
  /**
   The label's words.
   */
  const words = text.split(' ',);
  /**
   The first word, which is the package folder.
   */
  const folder = words[0] ?? '';
  if (!folder.startsWith('package/',)) return undefined;
  if (words[1] === 'part' && ((words[2] ?? '').includes('/',))) return {
    folder,
    part: words[2] ?? '',
  };
  return {
    folder,
    part: '',
  };
}

/**
 The group marker's text, for either the original command or GitHub's stored form.

 @param message - the line

 @returns the group's text, or nothing when the line opens no group

 @example
 ```ts
 groupTextOf('##[group]package/a/core (1 of 2)'); // 'package/a/core (1 of 2)'
 ```
 */
function groupTextOf(message: string,): string | undefined {
  if (message.startsWith('::group::',)) return message.slice('::group::'.length,);
  if (message.startsWith('##[group]',)) return message.slice('##[group]'.length,);
  return undefined;
}

/**
 The key one package label stands under: its folder alone for a whole package, with its part after a hash otherwise.

 @param folder - the package folder

 @param part - the part, empty for a whole package

 @returns the key

 @example
 ```
 packageKeyOf({ folder: 'package/a/core', part: '' }); // 'package/a/core'
 ```
 */
function packageKeyOf({
  folder,
  part,
}: {
  readonly folder: string;
  readonly part: string;
}): string {
  return part === '' ? folder : `${folder}#${part}`;
}

/**
 Removes a key from a map when it is there.

 @param map - the map

 @param key - the key to remove

 @example
 ```ts
 maybeDelete(new Map([['a', 1]]), 'a');
 ```
 */
function maybeDelete<Value,>(map: Map<string, Value>, key: string,): void {
  if (map.has(key,)) map.delete(key,);
}

/**
 What the package-tests job logs of one run measured.

 @param entries - the run log's entries

 @returns whole-package times by folder and file times by folder and file

 @example
 ```ts
 packageTestsMeasurementsOfLog({ entries: [] });
 ```
 */
export function packageTestsMeasurementsOfLog({ entries, }: {
  readonly entries: readonly LogEntry[];
},): {
  readonly packageMilliseconds: ReadonlyMap<string, number>;
  readonly fileMilliseconds: ReadonlyMap<string, ReadonlyMap<string, number>>;
} {
  /**
   Whole package times of packages that passed.
   */
  const packageMilliseconds = new Map<string, number>();
  /**
   File times of passed groups, moved to folders when their group passes.
   */
  const fileMilliseconds = new Map<string, Map<string, number>>();
  /**
   Pending file times by group key.
   */
  const groupFiles = new Map<string, GroupFileTime[]>();
  /**
   Pending package-time lines by group key.
   */
  const pendingTimes = new Map<string, number>();
  /**
   Folders that had a red package or part in this run.
   */
  const redFolders = new Set<string>();
  /**
   The key of the group the log is inside, absent outside a group.
   */
  let currentKey: string | undefined;
  /**
   The job display name whose lines are being read.
   */
  let currentJob = '';
  for (const entry of entries) {
    if (!entry.job.startsWith(PACKAGE_TESTS_JOB_PREFIX,)) continue;
    if (entry.job !== currentJob) {
      currentJob = entry.job;
      currentKey = undefined;
    }
    /**
     The line's message.
     */
    const message = entry.message;
    /**
     The group text, when this line opens a group.
     */
    const groupText = groupTextOf(message,);
    if (groupText !== undefined) {
      /**
       The label the group text begins with, before its ` (i of n)`.
       */
      const label = groupText.split(' ',)
        .slice(
          0,
          3,
        )
        .join(' ',);
      /**
       The group's package label.
       */
      const labelParts = packageLabelOf(label,);
      if (labelParts !== undefined) {
        currentKey = packageKeyOf(labelParts,);
        if (!groupFiles.has(currentKey,)) groupFiles.set(
          currentKey,
          [],
        );
      }
      continue;
    }
    if ((message === '::endgroup::') || (message === '##[endgroup]')) {
      currentKey = undefined;
      continue;
    }
    if (message.startsWith('unit test file passed: ',)) {
      if (currentKey === undefined) continue;
      /**
       The file and seconds the line names.
       */
      const time = fileTimeTextOfLine(message,);
      if (!time.present) continue;
      /**
       The group's key.
       */
      const key = currentKey;
      /**
       The key's package label, from its folder and part.
       */
      const [folder = '', part = '',] = key.split('#',);
      /**
       The file relative to its package folder.
       */
      let file = time.value.file;
      if (file.startsWith(`${folder}/`,)) file = file.slice(folder.length + 1,);
      groupFiles.get(key,)
        ?.push({
          file,
          milliseconds: time.value.seconds * 1_000,
        },);
      continue;
    }
    if (message.startsWith('package-time ',)) {
      /**
       The line's words.
       */
      const words = message.split(' ',);
      /**
       The package folder.
       */
      const folder = words[1] ?? '';
      /**
       The milliseconds text.
       */
      const milliseconds = wholeNumberTextOf(words[2] ?? '',);
      if ((milliseconds === undefined) || (!folder.startsWith('package/',))) continue;
      /**
       The part word, when the line names one.
       */
      const partWord = words.slice(3,)
        .find(function isPart(word: string,): boolean {
          return word.startsWith('part=',);
        },);
      /**
       The part numbers.
       */
      const part = partWord === undefined ? '' : partWord.slice('part='.length,);
      pendingTimes.set(
        packageKeyOf({
          folder,
          part,
        },),
        milliseconds,
      );
      continue;
    }
    if (message.startsWith('Passed ',)) {
      /**
       Where the folder label ends and the seconds begin.
       */
      const inAt = message.indexOf(' in ',);
      if (inAt === (-1)) continue;
      /**
       The package label of the pass line.
       */
      const labelParts = packageLabelOf(message.slice('Passed '.length, inAt,),);
      if (labelParts === undefined) continue;
      /**
       The key of the passed package or part.
       */
      const key = packageKeyOf(labelParts,);
      /**
       Its measured time, when the log printed one.
       */
      const milliseconds = pendingTimes.get(key,);
      if (milliseconds !== undefined) {
        if (labelParts.part === '') packageMilliseconds.set(labelParts.folder, milliseconds);
        for (const fileTime of groupFiles.get(key,) ?? []) {
          /**
           This folder's file times, made at its first passed file.
           */
          let files = fileMilliseconds.get(labelParts.folder,);
          if (files === undefined) {
            files = new Map();
            fileMilliseconds.set(
              labelParts.folder,
              files,
            );
          }
          files.set(
            fileTime.file,
            fileTime.milliseconds,
          );
        }
      }
      pendingTimes.delete(key,);
      continue;
    }
    /**
     What follows an error annotation's mark, when this line is one.
     */
    const errorText = errorTextOf(message,);
    if (errorText !== undefined) {
      /**
       What follows the error command.
       */
      const rest = errorText;
      /**
       Where a label ends before an explanation.
       */
      const redAt = rest.indexOf(' is red:',);
      /**
       Where a not-looked-at label ends.
       */
      const notLookedAt = rest.indexOf(' was not looked at:',);
      /**
       Where the label ends.
       */
      const end = redAt !== (-1) ? redAt : notLookedAt;
      if (end === (-1)) continue;
      /**
       The package label of the error.
       */
      const labelParts = packageLabelOf(rest.slice(
        0,
        end,
      ),);
      if (labelParts === undefined) continue;
      redFolders.add(labelParts.folder,);
      pendingTimes.delete(packageKeyOf(labelParts,),);
    }
  }
  for (const folder of redFolders) {
    maybeDelete(
      packageMilliseconds,
      folder,
    );
    maybeDelete(
      fileMilliseconds,
      folder,
    );
  }
  return {
    packageMilliseconds,
    fileMilliseconds,
  };
}
