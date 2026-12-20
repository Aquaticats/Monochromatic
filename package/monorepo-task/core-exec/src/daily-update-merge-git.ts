/**
 The daily update's Git-backed reads and three-way text merge: reading a path at a commit and merging the base, the
 merged branch and the update's work without writing conflict markers.

 @module
 */

import {
  spawn,
} from 'node:child_process';
import {
  once,
} from 'node:events';
import {
  mkdir,
  mkdtempDisposable,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { text, } from 'node:stream/consumers';

import {
  FILE_NOT_THERE,
  type FileText,
} from './daily-update-file-absence.ts';
import { MERGE_CONFLICT, } from './daily-update-merge-text.ts';

/**
 Exit status Git gives a three-way merge of two texts that conflict, or the highest conflict count it reports; a status
 at or above this is an error rather than a count of conflicts (`git-merge-file` documents the count capped at 127).
 */
const GIT_MERGE_FILE_CONFLICT_CEILING = 128;

/**
 One Git command's exact output and exit status, with no final newline stripped.
 */
type ExactGitAnswer = {
  /**
   Exit status of the command.
   */
  readonly exitCode: number;
  /**
   Standard output exactly as Git printed it.
   */
  readonly stdout: string;
  /**
   Standard error as Git printed it.
   */
  readonly stderr: string;
};

/**
 Runs one Git command in a repository and reads both streams to their end without stripping anything.

 @param repository - absolute repository path

 @param args - arguments after `git -C <repository>`

 @returns the exit status and both streams exact

 @example
 ```ts
 await runGitExact({ repository: '/r', args: ['cat-file', '-p', 'HEAD:a',], },);
 ```
 */
async function runGitExact({
  repository,
  args,
}: {
  readonly repository: string;
  readonly args: readonly string[];
},): Promise<ExactGitAnswer> {
  /**
   The running Git process.
   */
  const child = spawn(
    'git',
    [
      '-C',
      repository,
      ...args,
    ],
    {
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
    },
  );
  // Both streams are read to their end while waiting for the close, so a full pipe cannot stall the child.
  /**
   Both streams and the close event.
   */
  const [stdout, stderr,] = await Promise.all([
    text(child.stdout,),
    text(child.stderr,),
    once(
      child,
      'close',
    ),
  ],);
  return {
    exitCode: child.exitCode ?? (-1),
    stdout,
    stderr,
  };
}

/**
 Reads a repository-relative path's text at a commit through Git, answering absence when the commit does not carry it.

 @param repository - absolute repository path

 @param commit - commit object name

 @param path - repository-relative path

 @returns the path's text at that commit exact, or `FILE_NOT_THERE`

 @throws Error when Git fails for a reason other than the path being absent

 @example
 ```ts
 await readTextAtCommit({ repository: '/r', commit: 'HEAD', path: 'rust-catalog.toml', },);
 ```
 */
export async function readTextAtCommit({
  repository,
  commit,
  path,
}: {
  readonly repository: string;
  readonly commit: string;
  readonly path: string;
},): Promise<FileText> {
  /**
   What Git answered for the blob at that commit.
   */
  const result = await runGitExact({
    repository,
    args: [
      'cat-file',
      '-p',
      `${commit}:${path}`,
    ],
  },);
  if (result.exitCode === 0)
    return result.stdout;
  if (
    result.stderr
      .includes('does not exist in',)
  )
    return FILE_NOT_THERE;
  throw new Error(
    `git cat-file -p ${commit}:${path} exited with status ${String(result.exitCode,)}: ${result.stderr}`,
  );
}

/**
 Makes one text of a base, the branch's head and the update's work with Git's own three-way merge.

 The three texts are written into a disposable folder under the repository's `.cache` and removed however the command
 ends; a conflict answers {@link MERGE_CONFLICT} rather than a text holding conflict markers.

 @param repository - absolute repository path

 @param base - the file's text when the group began

 @param head - the file's text on the branch after the merge

 @param work - the file's text as the update left it

 @returns the merged text exact, or `MERGE_CONFLICT`

 @throws Error when Git fails to merge rather than reporting a conflict

 @example
 ```ts
 await mergeThreeTexts({ repository: '/r', base, head, work, },);
 ```
 */
export async function mergeThreeTexts({
  repository,
  base,
  head,
  work,
}: {
  readonly repository: string;
  readonly base: string;
  readonly head: string;
  readonly work: string;
},): Promise<string | typeof MERGE_CONFLICT> {
  /**
   The repository's cache folder, where the disposable merge folder sits.
   */
  const cache = join(
    repository,
    '.cache',
  );
  await mkdir(
    cache,
    { recursive: true, },
  );
  /**
   The disposable folder holding the three texts for Git's merge; `await using` removes it however the function ends.
   */
  await using folder = await mkdtempDisposable(join(
    cache,
    'chromapm-daily-update-merge-',
  ),);
  /**
   Paths of the head, base and work texts in the disposable folder.
   */
  const [headPath, basePath, workPath,] = await Promise.all([
    writeTextFile({
      path: join(
        folder.path,
        'head',
      ),
      text: head,
    },),
    writeTextFile({
      path: join(
        folder.path,
        'base',
      ),
      text: base,
    },),
    writeTextFile({
      path: join(
        folder.path,
        'work',
      ),
      text: work,
    },),
  ],);
  /**
   What Git's three-way merge answered.
   */
  const result = await runGitExact({
    repository,
    args: [
      'merge-file',
      '-p',
      '--',
      headPath,
      basePath,
      workPath,
    ],
  },);
  if (result.exitCode === 0)
    return result.stdout;
  if (result.exitCode <= 0)
    throw new Error(
      `git merge-file exited with status ${String(result.exitCode,)}: ${result.stderr}`,
    );
  if (result.exitCode >= GIT_MERGE_FILE_CONFLICT_CEILING)
    throw new Error(
      `git merge-file exited with status ${String(result.exitCode,)}: ${result.stderr}`,
    );
  return MERGE_CONFLICT;
}

/**
 Writes a text file in the disposable merge folder.

 @param path - absolute path to write

 @param text - text to write

 @returns the path written

 @example
 ```ts
 await writeTextFile({ path: '/r/.cache/merge/base', text: 'a\n', },);
 ```
 */
async function writeTextFile({
  path,
  text: content,
}: {
  readonly path: string;
  readonly text: string;
},): Promise<string> {
  await writeFile(
    path,
    content,
  );
  return path;
}
