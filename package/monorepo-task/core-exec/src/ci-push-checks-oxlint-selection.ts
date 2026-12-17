/**
 Selecting the packages a check's range changes: the TypeScript files a range holds and the package folders that own
 them.

 @module
 */

import { folderOfPath, } from './ci-push-checks-paths.ts';
import type { OxlintProgramRunner, } from './ci-push-checks-oxlint-program.ts';
import { WHOLE_TREE_START, } from './ci-push-checks-types.ts';

//region The paths the check reads and runs

/**
 The path patterns Git matches for TypeScript files.

 Git matches a pathspec holding a wildcard against the whole path, with `*` crossing folder separators, so each of these
 reads its files at any depth.
 */
export const TYPESCRIPT_PATHSPECS: readonly string[] = [
  '*.ts',
  '*.tsx',
  '*.mts',
  '*.cts',
];

//endregion The paths the check reads and runs

//region Selecting the packages a range changes

/**
 The paths one NUL-terminated Git listing holds.

 @param text - Git's standard output

 @returns each path, without repeats and without empty entries

 @example
 ```ts
 pathsOfListing({ text: 'a.ts\0b.ts\0' }); // ['a.ts', 'b.ts']
 ```
 */
export function pathsOfListing({ text, }: { readonly text: string; },): readonly string[] {
  /**
   The paths seen so far, in the order Git listed them.
   */
  const seen = new Set<string>();
  for (const path of text.split('\0',)) {
    if (path !== '') seen.add(path,);
  }
  return [...seen,];
}

/**
 Lists the TypeScript files one check's range changes.

 A whole-tree range lists every tracked TypeScript file; any other range diffs its commit against the head.

 @param since - the plan's own range value for this check

 @param cwd - the checkout

 @param run - what runs the `git` the selection reads

 @returns each repository-relative TypeScript path

 @throws {@link OxlintSelectionError} When Git cannot list the paths, because a lint that read nothing is not a lint

 @example
 ```ts
 await changedTypeScriptFiles({ since: '0123456789abcdef', cwd, run });
 ```
 */
export async function changedTypeScriptFiles({
  since,
  cwd,
  run,
}: {
  readonly since: string;
  readonly cwd: string;
  readonly run: OxlintProgramRunner;
},): Promise<readonly string[]> {
  /**
   The Git arguments of the listing this range asks for.
   */
  const args = since === WHOLE_TREE_START
    ? [
      'ls-files',
      '-z',
      '--',
      ...TYPESCRIPT_PATHSPECS,
    ]
    : [
      'diff',
      '--name-only',
      '--no-renames',
      '--diff-filter=ACMRT',
      '-z',
      since,
      'HEAD',
      '--',
      ...TYPESCRIPT_PATHSPECS,
    ];
  /**
   What Git answered.
   */
  const answer = await run({
    file: 'git',
    args,
    cwd,
  },);
  if (answer.status !== 0) {
    throw new OxlintSelectionError(
      `git ${args[0] ?? ''} ended with status ${String(answer.status,)}, so the Oxlint check would have read no package`,
    );
  }
  return pathsOfListing({ text: answer.stdout, },);
}

/**
 The package folders changed TypeScript files belong to, each once and ordered.

 @param files - repository-relative paths of changed TypeScript files

 @returns the package folders, ordered

 @example
 ```ts
 packagesOfTypeScriptFiles({ files: ['package/a/b/src/x.ts',], }); // ['package/a/b']
 ```
 */
export function packagesOfTypeScriptFiles({ files, }: {
  readonly files: readonly string[];
},): readonly string[] {
  /**
   The package folders found so far.
   */
  const packages = new Set<string>();
  for (const file of files) {
    /**
     The package folder that holds this file, when the file is inside one.
     */
    const found = folderOfPath(file,);
    if (found.present) packages.add(found.value,);
  }
  return [...packages,].toSorted(function byPath(
    left: string,
    right: string,
  ): number {
    return left.localeCompare(right,);
  },);
}

/**
 Git could not list the changed TypeScript files, so there is nothing to lint and nothing to claim.
 */
export class OxlintSelectionError extends Error {
  /**
   Creates the failure.

   @param message - what was asked and what answered
   */
  public constructor(message: string,) {
    super(message,);
    this.name = 'OxlintSelectionError';
  }
}

//endregion Selecting the packages a range changes
