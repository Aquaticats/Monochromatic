/**
 What a quick check reads from a range that moved or deleted tracked files: the strings one search looks for, the
 files and pages a range leaves out, and the reader of one line of `git grep --line-number`.

 The check program is `quick-checks-a-moved-file-is-named-nowhere-at-its-old-place.ts`, which searches the head tree once
 with every string this module builds.

 @module
 */

import { folderOfPath, } from './ci-push-checks-paths.ts';
import {
  type Absence,
  NOTHING_FOUND,
  present,
} from './ci-push-checks-types.ts';

//region The words the check reads

/**
 The marker a line that means to name an old place carries, with its reason after it.
 */
export const THE_OLD_PLACE_MARKER = 'names-the-old-place-on-purpose:';

/**
 The old file names that say nothing of their folder, which a search names with the folder beside them.
 */
const NAMES_THAT_NEED_THEIR_FOLDER: ReadonlySet<string> = new Set([
  'mod.rs',
  'lib.rs',
  'index.ts',
],);

/**
 The suffixes of the pages a person reads today, whose lines that still name an old place are named but do not fail the
 check.
 */
const PAGE_SUFFIXES: readonly string[] = [
  '.md',
  '.html',
];

/**
 The folders a range leaves out: the audit and handover records and the placement data of the Git program's source.
 */
const LEFT_OUT_FOLDERS: readonly string[] = [
  'doc/audit/',
  'doc/handover/',
  'package/git-policy/cli/layout-placement/',
];

/**
 The folders a range leaves out because `file-enforcer` writes them from other files.
 */
const GENERATED_FOLDERS: readonly string[] = [
  '.claude/',
  '.factory/',
  '.agents/rules/',
];

/**
 The generated files a range leaves out, each written by a generator of this repository: `file-enforcer.config.jsonc`
 writes `CLAUDE.md`, `LICENSE` and `file-enforcer.schema.json`, the package server configuration and the sandbox manifest
 come from their generators, and the lock files from their package managers.
 */
const GENERATED_FILES: ReadonlySet<string> = new Set([
  'CLAUDE.md',
  'LICENSE',
  'file-enforcer.schema.json',
  'pnpm-lock.yaml',
  'chromapm.lock.json',
  'browserslist-data.lock.json',
  'sandbox-deps.json',
  'package/config/pnpr/config.yaml',
],);

/**
 The end of every lock file's name, such as a crate's `Cargo.lock`, which is generated as well.
 */
const LOCK_FILE_END = '.lock';

/**
 The end of a folder's name holding the measurements of past runs, recorded so a check's choice can be read again.
 */
const MEASURED_FOLDER_END = '-measured-ranges';

/**
 The ends of the data files those measurements are written in.
 */
const MEASURED_DATA_ENDS: readonly string[] = [
  '.data.json',
  '.data.ts',
];

/**
 The file name of a fixture, which a range leaves out as a fixture whoever holds it.
 */
const FIXTURE_FILE_NAME = 'fixture.json';

/**
 The name of a folder holding fixtures, which a range leaves out.
 */
const FIXTURE_FOLDER_NAME = 'fixtures';

/**
 The number of digits four years take.
 */
const YEAR_DIGITS = 4;

/**
 The number of digits a month or a day takes.
 */
const MONTH_OR_DAY_DIGITS = 2;

/**
 The number of parts a calendar date has between its separators.
 */
const DATE_PART_COUNT = 3;

/**
 A calendar date's separator, written `YYYY-MM-DD`.
 */
const DATE_SEPARATOR = '-';

/**
 The number of separators a calendar date holds.
 */
const DATE_SEPARATORS = 2;

/**
 How many characters a calendar date takes.
 */
const DATE_LENGTH = YEAR_DIGITS
  + MONTH_OR_DAY_DIGITS
  + MONTH_OR_DAY_DIGITS
  + (DATE_SEPARATOR.length * DATE_SEPARATORS);

//endregion The words the check reads

//region Reading a path

/**
 One tracked file a range moved or deleted. The new path is empty for a deleted file; a moved link keeps the name of a
 folder rather than of a file.
 */
export type MovedFile = {
  /**
   The path the file stood at in the base commit.
   */
  readonly oldPath: string;
  /**
   The path the file stands at in the head commit, or the empty string for a deleted file.
   */
  readonly newPath: string;
  /**
   Whether the entry was a link rather than a file.
   */
  readonly isALink: boolean;
};

/**
 One old place the search names: the path that moved or was deleted, and the place it stands at now, or the empty string
 for a deleted file.
 */
export type OldPlace = {
  /**
   The path the file stood at before the range.
   */
  readonly oldPath: string;
  /**
   The path the file stands at after the range, or the empty string for a deleted file.
   */
  readonly newPath: string;
};

/**
 Whether a character is a decimal digit.

 @param character - one character

 @returns whether it is `0` to `9`

 @example
 ```ts
 isDigit('7'); // true
 ```
 */
function isDigit(character: string,): boolean {
  return (character >= '0') && (character <= '9');
}

/**
 Whether every character of a text is a decimal digit.

 @param text - the text to check

 @returns whether every character is `0` to `9`

 @example
 ```ts
 allDigits('2027'); // true
 ```
 */
function allDigits(text: string,): boolean {
  for (const character of text) {
    if (!isDigit(character,)) return false;
  }
  return true;
}

/**
 Whether a path holds a calendar date `YYYY-MM-DD`, which marks a record of one past day.

 @param path - repository-relative path

 @returns whether it holds a date

 @example
 ```ts
 holdsADate('doc/planning/page-2027-01-02.md'); // true
 ```
 */
function holdsADate(path: string,): boolean {
  for (let at = 0; (at + DATE_LENGTH) <= path.length; at += 1) {
    /**
     The candidate text of that place.
     */
    const candidate = path.slice(
      at,
      at + DATE_LENGTH,
    );
    /**
     The candidate's parts between its separators.
     */
    const parts = candidate.split(DATE_SEPARATOR,);
    if (parts.length !== DATE_PART_COUNT) continue;
    /**
     The year of the candidate.
     */
    const year = parts[0] ?? '';
    /**
     The month of the candidate.
     */
    const month = parts[1] ?? '';
    /**
     The day of the candidate.
     */
    const day = parts[2] ?? '';
    if ((year.length !== YEAR_DIGITS) || (month.length !== MONTH_OR_DAY_DIGITS)) continue;
    if (day.length !== MONTH_OR_DAY_DIGITS) continue;
    if (!allDigits(year,)) continue;
    if (!allDigits(month,)) continue;
    if (!allDigits(day,)) continue;
    return true;
  }
  return false;
}

/**
 A path's file name: what follows its last separator.

 @param path - repository-relative path

 @returns the file name

 @example
 ```ts
 fileNameOf('package/a/b/src/x.ts'); // 'x.ts'
 ```
 */
export function fileNameOf(path: string,): string {
  return path.slice(path.lastIndexOf('/',) + 1,);
}

/**
 The folder a path stands in, or the empty string for a path at the repository root.

 @param path - repository-relative path

 @returns the folder

 @example
 ```ts
 folderHolding('package/a/b/src/x.ts'); // 'package/a/b/src'
 ```
 */
export function folderHolding(path: string,): string {
  /**
   Where the last separator stands, or -1 when the path holds none.
   */
  const at = path.lastIndexOf('/',);
  return at === (-1)
    ? ''
    : path.slice(
      0,
      at,
    );
}

/**
 The path of a file below its package folder, or nothing for a path outside `package/` or for the package folder itself.

 @param path - repository-relative path

 @returns the path after `package/<category>/<name>/`

 @example
 ```ts
 belowThePackage('package/a/b/src/x.ts').value; // 'src/x.ts'
 ```
 */
function belowThePackage(path: string,): Absence<string> {
  /**
   The package folder holding that path.
   */
  const folder = folderOfPath(path,);
  if (!folder.present) return NOTHING_FOUND;
  /**
   The package folder as a path.
   */
  const folderPath = folder.value;
  /**
   The path after that folder and its separator.
   */
  const below = path.slice(folderPath.length + 1,);
  return below === '' ? NOTHING_FOUND : present(below,);
}

/**
 The path a search looks for in an old place: the path below its package when that differs from the new place's path
 below its own package, and the whole old path otherwise, because a path the new place carries as well cannot tell the
 two apart.

 @param belowOld - the old path below its package, when it has one

 @param belowNew - the new path below its package, when it has one

 @param wholeOldPath - the whole old path

 @returns the string to search for

 @example
 ```ts
 differentPath({ belowOld: present('src/old/x.rs'), belowNew: present('src/x.rs'), wholeOldPath: 'package/a/b/src/old/x.rs' });
 ```
 */
function differentPath({
  belowOld,
  belowNew,
  wholeOldPath,
}: {
  readonly belowOld: Absence<string>;
  readonly belowNew: Absence<string>;
  readonly wholeOldPath: string;
},): string {
  // A path outside a package has no path below one, so its whole path is the only string that names it.
  if (!belowOld.present) return wholeOldPath;
  /**
   The old path below its package.
   */
  const oldBelow = belowOld.value;
  /**
   The new path below its package, or the empty string when the new place has none.
   */
  const newBelow = belowNew.present ? belowNew.value : '';
  if (oldBelow !== newBelow) return oldBelow;
  return wholeOldPath;
}

/**
 Whether a line of that file is not worth naming: its file is a record of a past moment or a fixture or a generated file
 the range leaves out.

 @param path - repository-relative path

 @returns whether lines of that file are left out or counted as not worth naming

 @example
 ```ts
 leftOut('doc/audit/one-2027-01-02.md'); // true
 ```
 */
export function leftOut(path: string,): boolean {
  if (LEFT_OUT_FOLDERS.some(function startsWithFolder(folder: string,): boolean {
    return path.startsWith(folder,);
  },)) return true;
  if (GENERATED_FOLDERS.some(function startsWithFolder(folder: string,): boolean {
    return path.startsWith(folder,);
  },)) return true;
  if (holdsADate(path,)) return true;
  /**
   The parts of that path.
   */
  const parts = path.split('/',);
  /**
   The file name of that path.
   */
  const fileName = fileNameOf(path,);
  if (parts.includes(FIXTURE_FOLDER_NAME,) || (fileName === FIXTURE_FILE_NAME)) return true;
  if (GENERATED_FILES.has(path,) || fileName.endsWith(LOCK_FILE_END,)) return true;
  if (parts.some(function isMeasuredFolder(part: string,): boolean {
    return part.endsWith(MEASURED_FOLDER_END,);
  },)) return true;
  return MEASURED_DATA_ENDS.some(function isMeasuredData(end: string,): boolean {
    return fileName.endsWith(end,);
  },);
}

/**
 Whether a path is a page another person reads today.

 @param path - repository-relative path

 @returns whether it is a page, whose stale line does not make the check red

 @example
 ```ts
 isAPage('doc/troubleshooting/a-page.md'); // true
 ```
 */
export function isAPage(path: string,): boolean {
  return PAGE_SUFFIXES.some(function endsWithPageSuffix(suffix: string,): boolean {
    return path.endsWith(suffix,);
  },);
}

//endregion Reading a path

//region The strings one search looks for

/**
 Every string the search looks for, each with the old place it names: the old path or the path below the old package, a
 folder the range emptied, and a quoted file name that no other tracked file carries.

 @param moved - the files the range moved or deleted

 @param trackedPaths - the paths tracked at the head commit

 @returns each search string and the old place it names

 @example
 ```ts
 searchPatternsOf({ moved, trackedPaths });
 ```
 */
export function searchPatternsOf({
  moved,
  trackedPaths,
}: {
  readonly moved: readonly MovedFile[];
  readonly trackedPaths: readonly string[];
},): ReadonlyMap<string, OldPlace> {
  /**
   The tracked paths carrying each file name, so a bare file name is searched only when no other tracked path carries it.
   */
  const holdersByFileName = new Map<string, string[]>();
  /**
   Every folder holding a tracked path at the head, so a folder the range emptied is searched and one that still holds
   files is not.
   */
  const trackedFolders = new Set<string>();
  for (const path of trackedPaths) {
    /**
     The file name of that tracked path.
     */
    const fileName = fileNameOf(path,);
    /**
     The tracked paths carrying that name so far.
     */
    const holders = holdersByFileName.get(fileName,) ?? [];
    holders.push(path,);
    holdersByFileName.set(
      fileName,
      holders,
    );
    /**
     The parts of that tracked path.
     */
    const parts = path.split('/',);
    for (let count = 1; count < parts.length; count += 1) {
      /**
       The folder the first parts name.
       */
      const folder = parts.slice(
        0,
        count,
      );
      trackedFolders.add(folder.join('/',),);
    }
  }
  /**
   Every search string with the old place it names.
   */
  const patterns = new Map<string, OldPlace>();

  /**
   Adds one search string when it has text and no earlier old place claimed it.

   @param pattern - the string to look for

   @param place - the old place it names
   */
  function add({
    pattern,
    place,
  }: {
    readonly pattern: string;
    readonly place: OldPlace;
  },): void {
    if ((pattern === '') || patterns.has(pattern,)) return;
    patterns.set(
      pattern,
      place,
    );
  }

  for (const file of moved) {
    if (leftOut(file.oldPath,)) continue;
    /**
     The old place this file names.
     */
    const place: OldPlace = {
      oldPath: file.oldPath,
      newPath: file.newPath,
    };
    /**
     The old path below its package, when it has one.
     */
    const belowOld = belowThePackage(file.oldPath,);
    /**
     The new path below its package, when it has one.
     */
    const belowNew = file.newPath === '' ? NOTHING_FOUND : belowThePackage(file.newPath,);
    add({
      pattern: differentPath({
        belowOld,
        belowNew,
        wholeOldPath: file.oldPath,
      },),
      place,
    },);
    /**
     The folder the file stood in, which a search names when the range emptied it.
     */
    const oldFolder = folderHolding(file.oldPath,);
    /**
     The folder the file stands in now, or the empty string for a deleted file.
     */
    const newFolder = file.newPath === '' ? '' : folderHolding(file.newPath,);
    if ((oldFolder !== '') && (!trackedFolders.has(oldFolder,))) {
      /**
       The old folder below its package, when it has one.
       */
      const belowOldFolder = belowThePackage(oldFolder,);
      /**
       The new folder below its package, when it has one.
       */
      const belowNewFolder = newFolder === '' ? NOTHING_FOUND : belowThePackage(newFolder,);
      add({
        pattern: differentPath({
          belowOld: belowOldFolder,
          belowNew: belowNewFolder,
          wholeOldPath: oldFolder,
        },),
        place,
      },);
    }
    if (file.isALink) continue;
    /**
     The file's name, which a line may hold in quotes beside a folder of its own.
     */
    const fileName = fileNameOf(file.oldPath,);
    if (NAMES_THAT_NEED_THEIR_FOLDER.has(fileName,)) {
      /**
       The folder's own name beside the file's, which a line naming `mod.rs` must carry.
       */
      const named = oldFolder === '' ? fileName : `${fileNameOf(oldFolder,)}/${fileName}`;
      add({
        pattern: `'${named}'`,
        place,
      },);
      add({
        pattern: `"${named}"`,
        place,
      },);
      continue;
    }
    /**
     The tracked paths carrying this file name.
     */
    const holders = holdersByFileName.get(fileName,) ?? [];
    /**
     Whether the only tracked path with that name is the moved file's own new path, or none for a deleted file.
     */
    const onlyAtItsOwnPlace = (holders.length === 0)
      || ((holders.length === 1) && (holders[0] === file.newPath));
    if (!onlyAtItsOwnPlace) continue;
    add({
      pattern: `'${fileName}'`,
      place,
    },);
    add({
      pattern: `"${fileName}"`,
      place,
    },);
  }
  return patterns;
}

//endregion The strings one search looks for

//region Reading one line of the search answer

/**
 One numbered line of the search answer.

 @param path - the repository-relative path of the file

 @param lineNumber - the line's number in that file

 @param text - the line's text
 */
export type FoundLine = {
  /**
   The repository-relative path of the file holding the line.
   */
  readonly path: string;
  /**
   The line's number in that file.
   */
  readonly lineNumber: number;
  /**
   The line's text.
   */
  readonly text: string;
};

/**
 Splits one line of `git grep --line-number` into its path, its line number and its text.

 @param rest - the line after the tree name Git wrote before it

 @returns the parts, or nothing when it holds no numbered line

 @example
 ```ts
 parsedLineOf('package/a/x.ts:3:const x = 1;');
 ```
 */
export function parsedLineOf(rest: string,): Absence<FoundLine> {
  for (let colon = rest.indexOf(':',); colon !== (-1);) {
    /**
     The text after that colon.
     */
    const after = rest.slice(colon + 1,);
    /**
     How many digits that text starts with.
     */
    let digitsEnd = 0;
    while (digitsEnd < after.length) {
      /**
       The character at that place of the text after the colon.
       */
      const character = after.charAt(digitsEnd,);
      if (!isDigit(character,)) break;
      digitsEnd += 1;
    }
    if ((digitsEnd !== 0) && (after.charAt(digitsEnd,) === ':')) {
      /**
       The line number the digits name.
       */
      const lineDigits = after.slice(
        0,
        digitsEnd,
      );
      return present({
        path: rest.slice(
          0,
          colon,
        ),
        lineNumber: Number(lineDigits,),
        text: after.slice(digitsEnd + 1,),
      },);
    }
    colon = rest.indexOf(
      ':',
      colon + 1,
    );
  }
  return NOTHING_FOUND;
}

//endregion Reading one line of the search answer
