/**
 The job log lines naming the unit test files one work item runs, why each runs, and how many the package leaves out.

 Imports only `node:` builtins and sibling modules that do, because the job runs it with the runner's own Node.

 @module
 */

import type { PackageTestWork, } from './ci-push-checks-package-test-parts-of-packages.ts';

//region The log lines

/**
 The lines one work item adds to the job log for its unit test file selection.

 @param folder - the package folder

 @param partLabel - the part's label, empty for a whole package

 @param work - the work item

 @returns the lines to print, in order

 @example
 ```ts
 selectionLogLinesOf({ folder: 'package/a/core', partLabel: '', work });
 ```
 */
export function selectionLogLinesOf({
  folder,
  partLabel,
  work,
}: {
  readonly folder: string;
  readonly partLabel: string;
  readonly work: PackageTestWork;
}): readonly string[] {
  /**
   The work item's unit test files.
   */
  const { files, } = work;
  /**
   The count of active unit test files of this package.
   */
  const total = String(files.length,);
  if (work.selection === undefined) return [
    `unit test files ${folder}${partLabel}: running all ${total} active unit test files, leaving out 0`,
  ];
  /**
   The package's narrowed file selection.
   */
  const {selection} = work;
  if (selection.all) return [
    `unit test files ${folder}${partLabel}: running all ${total} active unit test files, leaving out 0 -- ${selection.reason}; files: ${files
      .join(' ',)}`,
  ];
  /**
   The reason of each selected file of the package, by its relative path.
   */
  const reasons = new Map(selection.files
    .map(function entryOf(entry): readonly [
      string,
      string
    ] {
      return [
        entry.file,
        entry.reason,
      ] as const;
    },),);
  return [
    `unit test files ${folder}${partLabel}: running ${total} of ${String(selection.total,)} active unit test files, leaving out ${String(selection.omitted,)} -- ${selection.reason}`,
    ...files.map(function fileLine(file: string,): string {
      return `    runs ${file} -- ${reasons.get(file,) ?? selection.reason}`;
    },),
  ];
}

//endregion The log lines
