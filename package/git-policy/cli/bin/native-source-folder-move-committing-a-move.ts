/**
 The move's one commit: what is staged, what a run refuses over an uncommitted path, and the check command that stands between
 the writes and the commit.
 */

import { execFile, } from 'node:child_process';
import { promisify, } from 'node:util';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import {
  dirname,
  join,
  relative,
  resolve,
} from 'node:path';
import {
  NO_GIT_ANSWER,
  type MovedPath,
  SourceFolderMoveRefusalError,
  type MoveOptions,
  type WritePlan,
} from './native-source-folder-move-types.ts';

/**
 `execFile` with a promise result, typed through Node's own adapter contract, as `bin/native-gate-run.ts` runs its own
 commands.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;

/**
 Runs one program without a shell and waits for it to end.
 */
const execFileAsync: typeof execFile.__promisify__ = promisifyExecFile(execFile,);

/**
 Largest stdout or stderr one command of the move may print before it is cut off: 64 MiB, the bound this step carried
 before the Oxlint round, as `bin/native-verification-process.ts` bounds its own captured commands.
 */
const OUTPUT_LIMIT_BYTES = 67_108_864;

/**
 How many lines of a command's own output a refusal names.
 */
const OUTPUT_TAIL_LINES = 20;

/**
 Refuses a move whose paths hold an uncommitted change, naming every path Git reports, before the first write.

 @param options - the move's own words

 @param paths - the paths the step reads or writes

 @param startCommit - the commit the move started from

 @throws SourceFolderMoveRefusalError when Git reports a change in one of those paths, or when Git cannot report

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
  /**
   What `git status --porcelain` answered for those paths.
   */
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
  throw new SourceFolderMoveRefusalError(
    `the move writes ${String(named.length,)} paths, and ${String(status.split('\n',)
      .length,)} of them hold an uncommitted change against ${startCommit}, so the move is refused before its first write:\n${status}`,
  );
}

/**
 Asks Git to unstage the paths a refused stage left in the index, naming what Git answered.

 Only the paths the starting commit holds are named: a target folder's new file is not in the index, and a `reset` of a
 path neither the index nor the commit knows is an error rather than a no-op.

 @param options - the move's own words

 @param startCommit - the commit the move started from

 @param written - the paths the move wrote, each under the crate's root

 @returns what Git answered, or the sentinel `NO_GIT_ANSWER` when Git answered nothing or the paths were not held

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
},): Promise<string | typeof NO_GIT_ANSWER> {
  if (written.length === 0) return NO_GIT_ANSWER;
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
    /**
     The paths of the starting commit that the named paths hold, one per line.
     */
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
    /**
     The held paths themselves, without the empty line a trailing newline writes.
     */
    /**
     The held paths themselves, without the empty line a trailing newline writes.
     */
    const paths: readonly string[] = held.split('\n',)
      .filter(function isPath(path): boolean {
        return path !== '';
      },);
    if (paths.length === 0) return NO_GIT_ANSWER;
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
    return NO_GIT_ANSWER;
  }
  catch (caught) {
    return caughtValueText(caught,);
  }
}

/**
 The folders a move empties, deepest first, each named by its path under the crate's root.

 @param sourceFolder - the source folder's path under `src/`

 @param moved - every path the move renamed, both ends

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

 @param options - the move's own words

 @param plan - everything the move writes, worked out before anything on disk changes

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
  const touched: readonly string[] = [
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
  ];
  /**
   Every touched path once, in the order the move touched it.
   */
  const paths: readonly string[] = [...new Set(touched,),]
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

 @param crateRoot - the crate's root

 @param repositoryRoot - the repository's root

 @param path - the path under the crate's root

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

 @param options - the move's own words

 @param args - the words one git command is given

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
  try {
    /**
     What the command wrote to its standard output.
     */
    const { stdout, } = await execFileAsync(
      'git',
      [...args,],
      {
        cwd: options.repositoryRoot,
        env: options.gitEnvironment,
        maxBuffer: OUTPUT_LIMIT_BYTES,
      },
    );
    return stdout.trim();
  }
  catch (caught) {
    throw new Error(
      `git ${args.join(' ',)} exited ${String(exitCodeOf({ caught, },),)}: ${stderrOf({ caught, },)}`,
      { cause: caught, },
    );
  }
}

/**
 Runs the check command the move was given, from the crate's root, and stops the move when it fails.

 @param crateRoot - the crate's root

 @param command - the check command's own words

 @returns the command and its exit status

 @throws SourceFolderMoveRefusalError when the command exits nonzero, naming it and the last lines it wrote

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
  try {
    await execFileAsync(
      '/bin/sh',
      [
        '-c',
        command,
      ],
      {
        cwd: crateRoot,
        maxBuffer: OUTPUT_LIMIT_BYTES,
      },
    );
    return {
      command,
      exitCode: 0,
    };
  }
  catch (caught) {
    throw new SourceFolderMoveRefusalError(
      `the check command '${command}' exited ${String(exitCodeOf({ caught, },),)} before the commit:\n${printedTailOf({ caught, },)}`,
    );
  }
}

/**
 One field of a value the kernel or Node answered with.

 @param value - the value to read

 @param name - the field's own name

 @returns the field, or nothing when the value carries none

 @example
 ```ts
 fieldOf({ value: caught, name: 'code' });
 ```
 */
function fieldOf({
  value,
  name,
}: {
  readonly value: unknown;
  readonly name: string;
},): unknown {
  return ((typeof value) === 'object') && (value !== null) ? Reflect.get(
    value,
    name,
  ) : undefined;
}

/**
 The status one finished command exited with, and 1 for a start that never happened.

 @param caught - the value `execFileAsync` rejected with

 @returns the status the value carries, or 1 when it carries none

 @example
 ```ts
 exitCodeOf({ caught });
 ```
 */
function exitCodeOf({ caught, }: { readonly caught: unknown; },): number {
  /**
   The status the value carries, when it carries one.
   */
  const code: unknown = fieldOf({
    value: caught,
    name: 'code',
  },);
  return (typeof code) === 'number' ? code : 1;
}

/**
 What one finished command wrote to its standard error stream.

 @param caught - the value `execFileAsync` rejected with

 @returns the error stream's text, and the empty string when the value carries none

 @example
 ```ts
 stderrOf({ caught });
 ```
 */
function stderrOf({ caught, }: { readonly caught: unknown; },): string {
  /**
   The error stream the value carries, when it carries one.
   */
  const stderr: unknown = fieldOf({
    value: caught,
    name: 'stderr',
  },);
  return (typeof stderr) === 'string' ? stderr : '';
}

/**
 The last lines one finished command printed, which a refusal names instead of its whole answer.

 @param caught - the value `execFileAsync` rejected with

 @returns the last lines of both streams, joined

 @example
 ```ts
 printedTailOf({ caught });
 ```
 */
function printedTailOf({ caught, }: { readonly caught: unknown; },): string {
  /**
   What the value printed on its standard output stream.
   */
  const stdout: unknown = fieldOf({
    value: caught,
    name: 'stdout',
  },);
  return `${(typeof stdout) === 'string' ? stdout : ''}\n${stderrOf({ caught, },)}`.split('\n',)
    .slice(-OUTPUT_TAIL_LINES,)
    .join('\n',);
}

/**
 Makes the move's one commit, with its message and every path the move wrote as its pathspecs.

 @param options - the move's own words

 @param paths - the paths the step reads or writes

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
