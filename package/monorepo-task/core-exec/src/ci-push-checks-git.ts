/**
 The Git reads the plan makes: what a commit is, whether one descends from another, what changed between two trees, and
 what a tree holds.

 Every read is answered from the checkout's own history, which the workflow's checkout step makes deep enough for the
 runs the record store names. `--no-renames` keeps one record per path, so a move is read as a removal and an addition
 rather than as neither.

 @module
 */

import { SelectionError, } from './ci-push-checks-error.ts';
import {
  NOTHING_FOUND,
  type Absence,
  present,
  type ProgramRunner,
} from './ci-push-checks-types.ts';

//region The statuses Git answers with

/**
 The exit status `git merge-base --is-ancestor` answers "no" with.
 */
const NOT_AN_ANCESTOR = 1;
/**
 The exit status a Git read answers when the object or commit it names is not in this checkout, which is what a shallow
 clone answers.
 */
const MISSING_OBJECT = 128;
/**
 The field separator of a NUL-delimited Git listing, which keeps a path holding a newline or a tab in one piece.
 */
const RECORD_SEPARATOR = '\0';
/**
 The character a commit's own path is joined to it with, as `git show <commit>:<path>` writes it.
 */
const COMMIT_PATH_SEPARATOR = ':';
/**
 The exit status that means the read succeeded.
 */
const SUCCEEDED = 0;
/**
 Which word of a `git cat-file --batch` header holds the object's size, after its object name and type.
 */
const HEADER_SIZE_WORD = 2;
/**
 How many words a header holds at its shortest: the object, its type and its size.
 */
const HEADER_WORDS = 3;

//endregion The statuses Git answers with

//region Reading through one program

/**
 One Git read, run without a shell so a path a change list holds can never become syntax.

 @param options - the runner and the Git arguments, after the program's own name

 @returns what Git wrote and what it answered

 @example
 ```ts
 await gitRead({ runner, args: ['rev-parse', '--verify', 'HEAD^{commit}'] });
 ```
 */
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
 The lines of one NUL-delimited listing, with the empty tail dropped.

 @param listing - what Git wrote for a `-z` listing

 @returns each record, in the order Git wrote them

 @example
 ```ts
 recordsOf('a.ts\0b.ts\0'); // ['a.ts', 'b.ts']
 ```
 */
function recordsOf(listing: string,): readonly string[] {
  return listing.split(RECORD_SEPARATOR,)
    .filter(function hasText(record: string,): boolean {
      return record !== '';
    },);
}

//endregion Reading through one program

//region The reads the plan makes

/**
 The commit one revision names.

 @param options - the runner and the revision

 @returns the full commit identifier, or {@link NOTHING_FOUND} for a revision this checkout cannot resolve

 @example
 ```ts
 await commitOf({ runner, revision: 'HEAD' });
 ```
 */
/**
 The commit one revision names.

 @param runner - the program every read goes through

 @param revision - the revision Git is asked about

 @returns the full commit identifier, or {@link NOTHING_FOUND} for a revision this checkout cannot resolve

 @example
 ```ts
 await commitOf({ runner, revision: 'HEAD' });
 ```
 */
export async function commitOf({
  runner,
  revision,
}: {
  readonly runner: ProgramRunner;
  readonly revision: string;
},): Promise<Absence<string>> {
  /**
   What this checkout answered for the revision.
   */
  const answer = await gitRead({
    runner,
    args: [
      'rev-parse',
      '--verify',
      '--quiet',
      `${revision}^{commit}`,
    ],
  },);
  if (answer.code !== SUCCEEDED) return NOTHING_FOUND;
  /**
   The first line of the answer, which is the identifier and nothing else.
   */
  const commit = answer.stdout
    .split('\n',)[0]
    ?.trim()
    ?? '';
  return commit === '' ? NOTHING_FOUND : present(commit,);
}

/**
 Whether one commit descends from another, which is what makes a past run's record count for this head.

 @param options - the runner, the commit that may be older, and this head

 @returns whether the older commit is in this head's history

 @example
 ```ts
 await isAncestorOf({ runner, candidate: record, head });
 ```
 */
/**
 Whether one commit descends from another, which is what makes a past run's record count for this head.

 @param runner - the program every read goes through

 @param candidate - the older commit a past run recorded

 @param head - the commit this run validates

 @returns whether the older commit is in this head's history

 @example
 ```ts
 await isAncestorOf({ runner, candidate: record, head });
 ```
 */
export async function isAncestorOf({
  runner,
  candidate,
  head,
}: {
  readonly runner: ProgramRunner;
  readonly candidate: string;
  readonly head: string;
},): Promise<boolean> {
  /**
   What Git answered about the relation between the two commits.
   */
  const answer = await gitRead({
    runner,
    args: [
      'merge-base',
      '--is-ancestor',
      candidate,
      head,
    ],
  },);
  if (answer.code === NOT_AN_ANCESTOR) return false;
  if (answer.code === MISSING_OBJECT) return false;
  return answer.code === SUCCEEDED;
}

/**
 Whether the checkout's history is cut at a shallow boundary.

 @param options - the runner

 @returns whether Git holds less than the whole history

 @throws {@link SelectionError} when the checkout's own depth cannot be read

 @example
 ```ts
 await isShallowRepository({ runner });
 ```
 */
/**
 Whether the checkout's history is cut at a shallow boundary.

 @param runner - the program every read goes through

 @returns whether Git holds less than the whole history

 @throws {@link SelectionError} when the checkout's own depth cannot be read

 @example
 ```ts
 await isShallowRepository({ runner });
 ```
 */
export async function isShallowRepository({
  runner,
}: {
  readonly runner: ProgramRunner;
},): Promise<boolean> {
  /**
   What Git answered about the checkout's own depth, which is `true` or `false` and nothing else.
   */
  const answer = await gitRead({
    runner,
    args: [
      'rev-parse',
      '--is-shallow-repository',
    ],
  },);
  if (answer.code !== SUCCEEDED) {
    throw new SelectionError(`whether this checkout is shallow could not be read: ${answer.stderr
      .trim()}`,);
  }
  return answer.stdout
    .trim()
    === 'true';
}

/**
 The moment Git wrote one commit.

 @param options - the runner and the commit

 @returns the commit's own committer date, or {@link NOTHING_FOUND} when this checkout cannot read the commit

 @example
 ```ts
 await committedAtOf({ runner, commit: record });
 ```
 */
/**
 The moment Git wrote one commit.

 @param runner - the program every read goes through

 @param commit - the commit whose own date is read

 @returns the commit's own committer date, or {@link NOTHING_FOUND} when this checkout cannot read the commit

 @example
 ```ts
 await committedAtOf({ runner, commit: record });
 ```
 */
export async function committedAtOf({
  runner,
  commit,
}: {
  readonly runner: ProgramRunner;
  readonly commit: string;
},): Promise<Absence<Date>> {
  /**
   What Git wrote for the commit's committer date, in the strict ISO 8601 form it is asked for.
   */
  const answer = await gitRead({
    runner,
    args: [
      'log',
      '-1',
      '--format=%cI',
      commit,
    ],
  },);
  if (answer.code !== SUCCEEDED) return NOTHING_FOUND;
  /**
   The moment the answer names, or nothing when it names no moment this program can read.
   */
  const moment = Date.parse(answer.stdout
    .trim(),);
  return Number.isNaN(moment,) ? NOTHING_FOUND : present(new Date(moment,),);
}

/**
 The commit two revisions last agreed on, which is where a cumulative comparison starts.

 @param options - the runner and the two revisions

 @returns the merge base's identifier, or {@link NOTHING_FOUND} when the two share no history this checkout holds

 @example
 ```ts
 await mergeBaseOf({ runner, left: base, right: head });
 ```
 */
/**
 The commit two revisions last agreed on, which is where a cumulative comparison starts.

 @param runner - the program every read goes through

 @param left - one of the two revisions compared

 @param right - the other revision compared

 @returns the merge base's identifier, or {@link NOTHING_FOUND} when the two share no history this checkout holds

 @example
 ```ts
 await mergeBaseOf({ runner, left: base, right: head });
 ```
 */
export async function mergeBaseOf({
  runner,
  left,
  right,
}: {
  readonly runner: ProgramRunner;
  readonly left: string;
  readonly right: string;
},): Promise<Absence<string>> {
  /**
   What Git answered for the best common ancestor of the two revisions.
   */
  const answer = await gitRead({
    runner,
    args: [
      'merge-base',
      left,
      right,
    ],
  },);
  if (answer.code !== SUCCEEDED) return NOTHING_FOUND;
  /**
   The identifier the answer names, as its only line.
   */
  const commit = answer.stdout
    .trim();
  return commit === '' ? NOTHING_FOUND : present(commit,);
}

/**
 Every path two commits differ in.

 @param options - the runner, the commit the range starts at, and the commit it ends at

 @returns each changed path once, in the order Git lists them

 @throws {@link SelectionError} when Git cannot compare the two commits

 @example
 ```ts
 await changedPathsOf({ runner, from: record, to: head });
 ```
 */
/**
 Every path two commits differ in.

 @param runner - the program every read goes through

 @param from - the folder the manifest sits in

 @param to - the commit the range ends at

 @returns each changed path once, in the order Git lists them

 @throws {@link SelectionError} when Git cannot compare the two commits

 @example
 ```ts
 await changedPathsOf({ runner, from: record, to: head });
 ```
 */
export async function changedPathsOf({
  runner,
  from,
  to,
}: {
  readonly runner: ProgramRunner;
  readonly from: string;
  readonly to: string;
},): Promise<readonly string[]> {
  /**
   What Git wrote for the comparison, one NUL-delimited path per change.
   */
  const answer = await gitRead({
    runner,
    args: [
      'diff',
      '--name-only',
      '--no-renames',
      '-z',
      from,
      to,
      '--',
    ],
  },);
  if (answer.code !== SUCCEEDED) {
    throw new SelectionError(`comparing ${from} with ${to} failed: ${answer.stderr
      .trim()}`,);
  }
  return recordsOf(answer.stdout,);
}

/**
 Every path one commit's tree holds.

 @param options - the runner and the commit

 @returns each path the tree holds, once each

 @throws {@link SelectionError} when the commit's tree cannot be listed

 @example
 ```ts
 await treePathsOf({ runner, commit: head });
 ```
 */
/**
 Every path one commit's tree holds.

 @param runner - the program every read goes through

 @param commit - the commit whose own tree is read

 @returns each path the tree holds, once each

 @throws {@link SelectionError} when the commit's tree cannot be listed

 @example
 ```ts
 await treePathsOf({ runner, commit: head });
 ```
 */
export async function treePathsOf({
  runner,
  commit,
}: {
  readonly runner: ProgramRunner;
  readonly commit: string;
},): Promise<readonly string[]> {
  /**
   What Git wrote for the tree, one NUL-delimited path per entry.
   */
  const answer = await gitRead({
    runner,
    args: [
      'ls-tree',
      '-r',
      '--name-only',
      '-z',
      commit,
    ],
  },);
  if (answer.code !== SUCCEEDED) {
    throw new SelectionError(`the tree of ${commit} could not be listed: ${answer.stderr
      .trim()}`,);
  }
  return recordsOf(answer.stdout,);
}

/**
 One file's text in one commit, which is how a manifest is read from the tree this run validates.

 @param options - the runner, the commit and the file's repository-relative path

 @returns the file's text, or {@link NOTHING_FOUND} when the commit holds no such file

 @example
 ```ts
 await fileTextOf({ runner, commit: head, path: 'package/logger/core/package.json' });
 ```
 */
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
      `${commit}${COMMIT_PATH_SEPARATOR}${path}`,
    ],
  },);
  return answer.code === SUCCEEDED ? present(answer.stdout,) : NOTHING_FOUND;
}

/**
 Whether the checkout's own working tree differs from the commit under test under one folder.

 A clean checkout at that commit holds every tracked file exactly as the commit does, so a manifest can be read from the
 disk instead of one `git show` per file. A checkout that differs, or that stands at another commit, answers yes and the
 commit's own trees are read instead.

 @param runner - the program every read goes through

 @param commit - the commit under test

 @param folder - the folder to ask about

 @returns whether any tracked file under that folder differs from the commit

 @example
 ```ts
 await checkoutDiffersUnder({ runner, commit: head, folder: 'package/' });
 ```
 */
export async function checkoutDiffersUnder({
  runner,
  commit,
  folder,
}: {
  readonly runner: ProgramRunner;
  readonly commit: string;
  readonly folder: string;
},): Promise<boolean> {
  /**
   The commit this checkout stands at, or nothing when it holds no commit at all.
   */
  const standing = await commitOf({
    runner,
    revision: 'HEAD',
  },);
  if ((!standing.present) || (standing.value !== commit)) return true;
  /**
   What Git answered about the tracked files under that folder, which is one line per file that differs.
   */
  const answer = await gitRead({
    runner,
    args: [
      'status',
      '--porcelain',
      '--untracked-files=no',
      '--',
      folder,
    ],
  },);
  if (answer.code !== SUCCEEDED) return true;
  return answer.stdout
    .trim()
    !== '';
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
function commitPathOf({
  commit,
  path,
}: {
  readonly commit: string;
  readonly path: string;
},): string {
  return `${commit}${COMMIT_PATH_SEPARATOR}${path}`;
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
  if (answer.code !== SUCCEEDED) {
    throw new SelectionError(`the files of ${commit} could not be read: ${answer.stderr
      .trim()}`,);
  }
  /**
   How far into the answer the reader has got.
   */
  const walk = { at: 0, };
  for (const path of paths) {
    /**
     Where the header line of this name ends.
     */
    const headerEnd = answer.stdout
      .indexOf(
      '\n',
      walk.at,
      );
    if (headerEnd === (-1)) break;
    /**
     The header's own words, which are the object, its type and its size.
     */
    const header = answer.stdout
      .slice(
      walk.at,
      headerEnd,
      )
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
      answer.stdout
        .slice(
        walk.at,
        walk.at + size,
        ),
    );
    walk.at += size + 1;
  }
  return texts;
}

/**
 The newest commit one head's history holds that is older than a moment.

 @param options - the runner, this head and the moment the window starts at

 @returns the commit the window starts at, or {@link NOTHING_FOUND} when every commit of this history is newer

 @example
 ```ts
 await commitBefore({ runner, head, moment: new Date() });
 ```
 */
/**
 The newest commit one head's history holds that is older than a moment.

 @param runner - the program every read goes through

 @param head - the commit this run validates

 @param moment - the moment the window starts at

 @returns the commit the window starts at, or {@link NOTHING_FOUND} when every commit of this history is newer

 @example
 ```ts
 await commitBefore({ runner, head, moment: new Date() });
 ```
 */
export async function commitBefore({
  runner,
  head,
  moment,
}: {
  readonly runner: ProgramRunner;
  readonly head: string;
  readonly moment: Date;
},): Promise<Absence<string>> {
  /**
   What Git wrote for the newest commit older than the moment, which is one line or nothing.
   */
  const answer = await gitRead({
    runner,
    args: [
      'rev-list',
      '-1',
      `--before=${moment.toISOString()}`,
      head,
    ],
  },);
  if (answer.code !== SUCCEEDED) return NOTHING_FOUND;
  /**
   The identifier the answer names, which is empty when the window covers the whole history.
   */
  const commit = answer.stdout
    .trim();
  return commit === '' ? NOTHING_FOUND : present(commit,);
}

//endregion The reads the plan makes
