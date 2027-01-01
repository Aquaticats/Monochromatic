/**
 Reading one file's text, or every file's text, out of a commit's tree through Git.

 @module
 */

import { Buffer, } from 'node:buffer';

import { SelectionError, } from './ci-push-checks-error.ts';
import {
  NOTHING_FOUND,
  present,
  type Absence,
  type ProgramRunner,
} from './ci-push-checks-types.ts';
import {
  commitPathOf,
  gitRead,
} from './ci-push-checks-git-reads.ts';

/**
 Which word of a `git cat-file --batch` header holds the object's size, after its object name and type.
 */
const HEADER_SIZE_WORD = 2;

/**
 How many words a header holds at its shortest: the object, its type and its size.
 */
const HEADER_WORDS = 3;

/**
 Which status a successful Git read ends with.
 */
const SUCCEEDED_STATUS = 0;

/**
 One file's text in one commit, which is how a manifest is read from the tree this run validates.

 @param runner - the program every read goes through

 @param commit - the commit whose own tree is read

 @param path - the repository-relative path or the API path read

 @returns the file's text, or {@link NOTHING_FOUND} when the commit holds no such file

 @example
 ```ts
 await fileTextOf({ runner, commit: head, path: 'package/logger/core/package.json' });
 ```
 */
export async function fileTextOf({
  runner,
  commit,
  path,
}: {
  readonly runner: ProgramRunner;
  readonly commit: string;
  readonly path: string;
},): Promise<Absence<string>> {
  /**
   What Git wrote for the file, which is its text and nothing else.
   */
  const answer = await gitRead({
    runner,
    args: [
      'show',
      commitPathOf({
        commit,
        path,
      },),
    ],
  },);
  return answer.code === SUCCEEDED_STATUS ? present(answer.stdout,) : NOTHING_FOUND;
}

/**
 Every file's text in one commit, read by one `git cat-file --batch` process.

 `--batch` answers each name with a header line, `<object> <type> <size>`, and then exactly that many bytes of the
 object's own content, so the reads are cut at the sizes the header states rather than at newlines a file may hold.

 @param runner - the program every read goes through

 @param commit - the commit the files are read from

 @param paths - every file's repository-relative path

 @returns each file's text by its repository-relative path, and no entry for a file this commit does not hold

 @throws {@link SelectionError} when the batch cannot be read, because a tree no reader could answer is not an empty tree

 @example
 ```ts
 await fileTextsOf({ runner, commit: head, paths: ['package/logger/core/package.json'] });
 ```
 */
export async function fileTextsOf({
  runner,
  commit,
  paths,
}: {
  readonly runner: ProgramRunner;
  readonly commit: string;
  readonly paths: readonly string[];
},): Promise<ReadonlyMap<string, string>> {
  /**
   Every file's text, by the path it was asked for.
   */
  const texts = new Map<string, string>();
  if (paths.length === 0) return texts;
  /**
   What one batch answered for every name, in the order the names were written.
   */
  const answer = await runner({
    program: 'git',
    args: [
      'cat-file',
      '--batch',
    ],
    input: `${paths.map(function nameOf(path: string,): string {
      return commitPathOf({
        commit,
        path,
      },);
    },)
      .join('\n',)}\n`,
  },);
  if (answer.code !== SUCCEEDED_STATUS) {
    throw new SelectionError(`the files of ${commit} could not be read: ${answer.stderr
      .trim()}`,);
  }
  /**
   The answer as the bytes Git wrote, because the sizes its headers state count bytes and a text with a character of
   more than one byte is shorter than its size.
   */
  const bytes = Buffer.from(
    answer.stdout,
    'utf8',
  );
  /**
   How far into the answer the reader has got.
   */
  const walk = { at: 0, };
  for (const path of paths) {
    /**
     Where the header line of this name ends.
     */
    const headerEnd = bytes.indexOf(
      '\n',
      walk.at,
    );
    if (headerEnd === (-1)) break;
    /**
     The header's own words, which are the object, its type and its size.
     */
    const header = bytes.subarray(
      walk.at,
      headerEnd,
    )
      .toString('utf8',)
      .split(' ',);
    walk.at = headerEnd + 1;
    if (header.length < HEADER_WORDS) continue;
    /**
     How many bytes of content follow the header, which a missing object reports as its own word.
     */
    const size = Math.trunc(Number(header[HEADER_SIZE_WORD],),);
    if (!Number.isSafeInteger(size,)) continue;
    texts.set(
      path,
      bytes.subarray(
        walk.at,
        walk.at + size,
      )
        .toString('utf8',),
    );
    walk.at += size + 1;
  }
  return texts;
}
