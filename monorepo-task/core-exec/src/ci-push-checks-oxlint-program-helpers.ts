/**
 Path helpers the Oxlint package check's program runner reads before starting a program.

 @module
 */

import {
  delimiter,
  join,
  relative,
  sep,
} from 'node:path';

/**
 Tell whether a package `BUILD` file declares one target name.

 @param buildText - package BUILD text

 @param targetName - Pants target name

 @returns true when the target is declared

 @example
 ```ts
 declaresTarget({ buildText: 'adhoc_tool(\n    name="build",\n)', targetName: 'build' });
 ```
 */
export function declaresTarget({
  buildText,
  targetName,
}: {
  readonly buildText: string;
  readonly targetName: string;
},): boolean {
  return buildText.split(
    '\n',
  )
    .some(function isTarget(line: string,): boolean {
      return line.trim() === `name="${targetName}",`;
    },);
}

/**
 The `PATH` one package's tools are found through: every `node_modules/.bin` from the package folder up to the root,
 then the inherited `PATH`.

 @param root - the checkout root

 @param cwd - the package folder

 @returns the `PATH` value

 @example
 ```ts
 pathWithPackageBins({ root: '/repo', cwd: '/repo/package/a/b' });
 ```
 */
export function pathWithPackageBins({
  root,
  cwd,
}: {
  readonly root: string;
  readonly cwd: string;
}): string {
  /**
   The path segments from the checkout root to the package folder.
   */
  const relativeParts = relative(
    root,
    cwd,
  )
    .split(sep,)
    .filter(function nonEmpty(part: string,): boolean {
      return part !== '';
    },);
  /**
   The package bin folders from deepest to the one under the checkout root.
   */
  const directories = relativeParts
    .map(function binFolderAtPart(
      _part: string,
      index: number,
    ): string {
      return join(
        root,
        ...relativeParts.slice(
          0,
          index + 1,
        ),
        'node_modules',
        '.bin',
      );
    },)
    .toReversed();
  /**
   The environment holding the inherited PATH.
   */
  const {
    PATH,
  } = process.env;
  /**
   The inherited PATH value, empty when it is unset.
   */
  const inheritedPath = PATH
    ?? '';
  directories.push(
    join(
      root,
      'node_modules',
      '.bin',
    ),
    inheritedPath,
  );
  return directories.join(delimiter,);
}
