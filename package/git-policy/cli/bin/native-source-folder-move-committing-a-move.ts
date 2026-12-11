/**
 The move's one commit: what is staged, what a run refuses over an uncommitted path, and the check command that stands between
 the writes and the commit.
 */

import {
  execFile,
} from 'node:child_process';
import {
  dirname,
  join,
  relative,
  resolve,
} from 'node:path';
import {
  type MovedPath,
  SourceFolderMoveRefusal,
  type MoveOptions,
  type WritePlan,
} from './native-source-folder-move-types.ts';

/**
 Refuses a move whose paths hold an uncommitted change, naming every path Git reports, before the first write.

 @param options - the move's options, every path the move writes and the commit it starts from

 @throws SourceFolderMoveRefusal when Git reports a change in one of those paths, or when Git cannot report

 @example
 ```ts
 await refuseUncommittedPaths({ options, paths, startCommit });
 ```
 */
export async function refuseUncommittedPaths({
  options,
  paths,
  startCommit,
}: {
  readonly options: MoveOptions;
  readonly paths: readonly string[];
  readonly startCommit: string;
}): Promise<void> {
  /**
   The repository's own path for each path the move writes.
   */
  const named: readonly string[] = paths.map(function asRepositoryPath(path): string {
    return repositoryPath({
      crateRoot: options.crateRoot,
      repositoryRoot: options.repositoryRoot,
      path,
    },);
  },);
  const status: string = await git({
    options,
    args: [
      'status',
      '--porcelain',
      '--untracked-files=all',
      '--',
      ...named,
    ],
  },);
  if (status === '') return;
  throw new SourceFolderMoveRefusal(
    `the move writes ${String(named.length,)} paths, and ${String(status.split('\n',)
      .length,)} of them hold an uncommitted change against ${startCommit}, so the move is refused before its first write:\n${status}`,
  );
}

/**
 Asks Git to unstage the paths a refused stage left in the index, naming what Git answered.

 Only the paths the starting commit holds are named: a target folder's new file is not in the index, and a `reset` of a
 path neither the index nor the commit knows is an error rather than a no-op.

 @param options - the move's options, the commit the move started from and every path it wrote

 @returns what Git answered, or nothing when Git answered nothing or the paths were not held

 @example
 ```ts
 await unstagePaths({ options, startCommit, written });
 ```
 */
export async function unstagePaths({
  options,
  startCommit,
  written,
}: {
  readonly options: MoveOptions;
  readonly startCommit: string;
  readonly written: readonly string[];
},): Promise<string | undefined> {
  if (written.length === 0) return undefined;
  /**
   The repository's own path for each path the move wrote.
   */
  const named: readonly string[] = written.map(function asRepositoryPath(path): string {
    return repositoryPath({
      crateRoot: options.crateRoot,
      repositoryRoot: options.repositoryRoot,
      path,
    },);
  },);
  try {
    const held: string = await git({
      options,
      args: [
        'ls-tree',
        '--name-only',
        '-r',
        startCommit,
        '--',
        ...named,
      ],
    },);
    const paths: readonly string[] = held.split('\n',)
      .filter(function isPath(path): boolean {
        return path !== '';
      },);
    if (paths.length === 0) return undefined;
    await git({
      options,
      args: [
        'reset',
        '--quiet',
        startCommit,
        '--',
        ...paths,
      ],
    },);
    return undefined;
  }
  catch (error) {
    return (error as Error).message;
  }
}

/**
 The folders a move empties, deepest first, each named by its path under the crate's root.

 @param options - the source folder and the paths the move renamed

 @returns each emptied folder's path under the crate's root

 @example
 ```ts
 emptiedFolders({ sourceFolder: 'lock', moved });
 ```
 */
export function emptiedFolders({
  sourceFolder,
  moved,
}: {
  readonly sourceFolder: string;
  readonly moved: readonly MovedPath[];
},): readonly string[] {
  /**
   Every folder a moved path left, which the move removes when it holds nothing.
   */
  const folders = new Set<string>();
  for (const path of moved) folders.add(dirname(path.from,),);
  folders.add(`src/${sourceFolder}`,);
  folders.add(`src/${sourceFolder}/uses`,);
  return [...folders,].toSorted(function deepestFirst(
    left,
    right
  ): number {
    return right.split('/',)
      .length
      - left.split('/',)
        .length;
  },);
}

/**
 Stages every path the plan wrote, both ends of each rename, with Git's own `add` on named pathspecs.

 The paths are named one by one and never with `--all`: this repository's wrapper refuses a bulk-staging pattern
 because it sweeps up paths the caller did not intend to stage, and a `git add` of a path Git no longer holds records
 its removal.

 @param options - the move's options and the plan

 @example
 ```ts
 await stageEveryPath({ options, plan });
 ```
 */
export async function stageEveryPath({
  options,
  plan,
}: {
  readonly options: MoveOptions;
  readonly plan: WritePlan;
},): Promise<void> {
  /**
   Every path the move touched, both ends of each rename.
   */
  const paths: readonly string[] = [
    ...plan.moved
      .map(function newEnd(moved): string {
        return moved.to;
      },),
    ...plan.moved
      .map(function oldEnd(moved): string {
        return moved.from;
      },),
    ...plan.texts
      .keys(),
    ...plan.removed,
    ...plan.linksMade
      .map(function pathOf(made): string {
        return made.path;
      },),
    ...plan.removedLinks,
    ...plan.allowList === undefined ? [] : [plan.allowList
      .path,],
    ...plan.itemList === undefined ? [] : [plan.itemList
      .path,],
  ].filter(function first(
    path,
    position,
    all
  ): boolean {
    return all.indexOf(path,) === position;
  },)
    .map(function asRepositoryPath(path): string {
      return repositoryPath({
        crateRoot: options.crateRoot,
        repositoryRoot: options.repositoryRoot,
        path,
      },);
    },);
  await git({
    options,
    args: [
      'add',
      '--',
      ...paths,
    ],
  },);
}

/**
 One path under the crate's root as the repository's own path.

 @param options - the crate's root, the repository's root and the path

 @returns the path as `git` names it from the repository's root

 @example
 ```ts
 repositoryPath({ crateRoot: '/repo/package/git-policy/cli', repositoryRoot: '/repo', path: 'src/native/mod.rs' });
 ```
 */
export function repositoryPath({
  crateRoot,
  repositoryRoot,
  path,
}: {
  readonly crateRoot: string;
  readonly repositoryRoot: string;
  readonly path: string;
},): string {
  return relative(
    repositoryRoot,
    join(
      crateRoot,
      path,
    ),
  );
}

/**
 Runs one `git` command in the repository, with the environment the move was given.

 @param options - the move's options and the command's words

 @returns what the command wrote to its standard output, trimmed

 @throws Error when `git` exits nonzero, with what it wrote to its error stream

 @example
 ```ts
 await git({ options, args: ['rev-parse', 'HEAD'] });
 ```
 */
export async function git({
  options,
  args,
}: {
  readonly options: MoveOptions;
  readonly args: readonly string[];
},): Promise<string> {
  return new Promise(function waited(
    resolve,
    reject
  ): void {
    execFile(
      'git',
      [...args,],
      {
        cwd: options.repositoryRoot,
        env: options.gitEnvironment,
        maxBuffer: 64 * 1_024
          * 1_024,
      },
      function answered(
        error,
        stdout,
        stderr
      ): void {
        if (error !== null) {
          reject(new Error(`git ${args.join(' ',)} exited ${String((error as { readonly code?: unknown; }).code,)}: ${stderr}`,),);
          return;
        }
        resolve(stdout.trim(),);
      },
    );
  },);
}

/**
 Runs the check command the move was given, from the crate's root, and stops the move when it fails.

 @param options - the crate's root and the command's words

 @returns the command and its exit status

 @throws SourceFolderMoveRefusal when the command exits nonzero, naming it and the last lines it wrote

 @example
 ```ts
 await runCheck({ crateRoot: '/repo/package/git-policy/cli', command: 'cargo check' });
 ```
 */
export async function runCheck({
  crateRoot,
  command,
}: {
  readonly crateRoot: string;
  readonly command: string;
},): Promise<{
  readonly command: string;
  readonly exitCode: number
}> {
  return new Promise(function waited(
    resolve,
    reject
  ): void {
    execFile(
      '/bin/sh',
      [
        '-c',
        command,
      ],
      {
        cwd: crateRoot,
        maxBuffer: 64 * 1_024
          * 1_024,
      },
      function answered(
        error,
        stdout,
        stderr
      ): void {
        const exitCode: number = error === null ? 0 : (typeof (error as { readonly code?: unknown; }).code) === 'number'
          ? (error as { readonly code: number; }).code
          : 1;
        if (exitCode !== 0) {
          const tail: string = `${stdout}\n${stderr}`.split('\n',)
            .slice(-20,)
            .join('\n',);
          reject(new SourceFolderMoveRefusal(
            `the check command '${command}' exited ${String(exitCode,)} before the commit:\n${tail}`,
          ),);
          return;
        }
        resolve({
          command,
          exitCode,
        },);
      },
    );
  },);
}

/**
 Makes the move's one commit, with its message and every path the move wrote as its pathspecs.

 @param options - the move's options and the paths the commit names

 @returns the hash the wrapper's own `rev-parse HEAD` answered

 @throws Error when the commit exits nonzero

 @example
 ```ts
 const hash = await commitMove({ options, paths });
 ```
 */
export async function commitMove({
  options,
  paths,
}: {
  readonly options: MoveOptions;
  readonly paths: readonly string[];
},): Promise<string> {
  await git({
    options,
    args: [
      'commit',
      '--message',
      options.message ?? '',
      '--',
      ...paths,
    ],
  },);
  return git({
    options,
    args: [
      'rev-parse',
      'HEAD',
    ],
  },);
}
