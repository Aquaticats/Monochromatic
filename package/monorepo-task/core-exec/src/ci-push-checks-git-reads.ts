/**
 Reading through one Git program: one read as the runner answers it, the records of a NUL-delimited listing, and the
 path a commit batches a file under.

 @module
 */

import { isCiPath, } from './ci-repository-paths.ts';
import type { ProgramRunner, } from './ci-push-checks-types.ts';

//region Reading through one program

/**
 The field separator of a NUL-delimited Git listing, which keeps a path holding a newline or a tab in one piece.
 */
const RECORD_SEPARATOR = '\0';
/**
 The character a commit's own path is joined to it with, as `git show <commit>:<path>` writes it.
 */
const COMMIT_PATH_SEPARATOR = ':';
/**
 One Git read, run without a shell so a path a change list holds can never become syntax.

 @param runner - the program every read goes through

 @param args - the arguments after the program name, which no shell reads

 @returns what Git wrote and what it answered

 @example
 ```ts
 await gitRead({ runner, args: ['rev-parse', '--verify', 'HEAD^{commit}'] });
 ```
 */
export function gitRead({
  runner,
  args,
}: {
  readonly runner: ProgramRunner;
  readonly args: readonly string[];
},): Promise<{
  readonly code: number;
  readonly stdout: string;
  readonly stderr: string
}> {
  return runner({
    program: 'git',
    args,
  },);
}

/**
 The paths in a NUL-delimited diff or tree listing that belong in the plan, with the empty tail dropped.

 @param listing - what Git wrote for a `-z` listing

 @returns each record, in the order Git wrote them

 @example
 ```ts
 recordsOf('a.ts\0b.ts\0'); // ['a.ts', 'b.ts']
 ```
 */
export function recordsOf(listing: string,): readonly string[] {
  return listing.split(RECORD_SEPARATOR,)
    .filter(function hasText(record: string,): boolean {
      return (record !== '') && isCiPath(record,);
    },);
}

/**
 The git path of one file in one commit, which `git cat-file --batch` reads.

 @param commit - the commit the file is read from

 @param path - the file's repository-relative path

 @returns the path text the batch reads

 @example
 ```ts
 commitPathOf({ commit: head, path: 'package/logger/core/package.json' });
 ```
 */
export function commitPathOf({
  commit,
  path,
}: {
  readonly commit: string;
  readonly path: string;
},): string {
  return `${commit}${COMMIT_PATH_SEPARATOR}${path}`;
}
//endregion Reading through one program
