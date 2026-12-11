/**
 The uncommitted changes a move refuses over, read from `git status` in porcelain form before the move's first write.
 */

import {
  join,
  relative,
} from 'node:path';
import {
  git,
} from './native-source-folder-move-committing-a-move.ts';
import {
  SourceFolderMoveRefusalError,
  type MoveOptions,
  PATHS_NAMED_IN_A_REFUSAL,
} from './native-source-folder-move-types.ts';

/**
 Refuses a move from a tree whose source root or allow lists hold a path that differs from `HEAD` or stands untracked.

 A process killed at any instruction is ordinary here, and nothing runs after a kill: a move killed between its renames and
 its commit leaves a tree a later run would read as a finished move and pass over. So a move reads its tree only when the
 tree holds nothing of its own, and a refusal names the paths (the first few, and the count) and prints the commands that
 put them back.

 The paths read are the crate's own source root and its two allow lists: `layout-allow-list/folder-rule.txt` and
 `layout-allow-list/file-rule.txt`.

 @param options - the move's own words

 @param sourceRoot - the crate's source root under `src/`

 @throws SourceFolderMoveRefusalError when Git reports a path of that tree, naming the paths and how to put them back

 @example
 ```ts
 await refuseDirtyTree({ options, sourceRoot: 'native' });
 ```
 */
export async function refuseDirtyTree({
  options,
  sourceRoot,
}: {
  readonly options: MoveOptions;
  readonly sourceRoot: string;
},): Promise<void> {
  /**
   The pathspecs a move reads its tree through.
   */
  const tree: readonly string[] = [
    join(
      options.crateRoot,
      'src',
      sourceRoot,
    ),
    join(
      options.crateRoot,
      'layout-allow-list',
      'folder-rule.txt',
    ),
    join(
      options.crateRoot,
      'layout-allow-list',
      'file-rule.txt',
    ),
  ].map(function underTheRepository(path): string {
    return relative(
      options.repositoryRoot,
      path,
    );
  },);
  /**
   What Git answers for the tree, one porcelain line for each path it reports.
   */
  const status: string = await git({
    options,
    args: [
      'status',
      '--porcelain',
      '--untracked-files=all',
      '--',
      ...tree,
    ],
  },);
  if (status === '') return;
  /**
   The paths Git reported, each as the path Git names it.
   */
  const paths: readonly string[] = porcelainPaths({ status, },);
  /**
   The paths a reader is shown, which is the first few and no more.
   */
  const shown: readonly string[] = paths.slice(
    0,
    PATHS_NAMED_IN_A_REFUSAL,
  );
  throw new SourceFolderMoveRefusalError(
    [
      `the tree holds ${String(paths.length,)} paths with changes against HEAD, or files Git does not track,`,
      `under '${tree.join(', ',)}', and a move read from it may pass over a folder a kill left half moved:`,
      `${shown.join(', ')},`,
      paths.length > shown.length ? `and ${String(paths.length - shown.length,)} more,` : '',
      'and the two commands that put the tree back are below, and following them discards every uncommitted change and every untracked file under those paths, a person\'s own work included:',
      `git restore --source=HEAD --staged --worktree -- ${tree.join(' ',)};`,
      `git clean --force -- ${tree.join(' ',)};`,
      `git status --porcelain -- ${tree.join(' ',)} lists every path.`,
    ].join(' ',),
  );
}

/**
 The path each porcelain line of `git status` names, the two status columns and the space after them taken away.

 A rename names both of its ends, and the path a reader needs is the one the file stands at now.

 @param status - what `git status --porcelain` answered

 @returns each path, in the order Git listed them

 @example
 ```ts
 porcelainPaths({ status: ' M src/lib.rs\n' }); // ['src/lib.rs']
 ```
 */
function porcelainPaths({ status, }: {
  readonly status: string;
},): readonly string[] {
  /**
   The two columns a porcelain line writes before its path.
   */
  const columns = 2;
  /**
   The arrow a rename puts between the path's two ends.
   */
  const arrow = ' -> ';
  /**
   The paths, each as Git names it.
   */
  const paths: string[] = [];
  for (const line of status.split('\n',)) {
    if (line === '') continue;
    /**
     The path a porcelain line names, without the columns in front of it.
     */
    const named: string = line.slice(columns,)
      .trimStart();
    /**
     Where the arrow of a rename stands in the line, or nothing when the line names one path.
     */
    const arrowAt: number = named.indexOf(arrow,);
    paths.push(unquoted({
      text: arrowAt === (-1) ? named : named.slice(arrowAt + arrow.length,),
    },),);
  }
  return paths;
}

/**
 One path as Git quotes it, without the quotes Git puts around a path that holds a space or a quote.

 @param text - the path Git wrote

 @returns the path without its quotes

 @example
 ```ts
 unquoted({ text: '"src/a b.rs"' }); // 'src/a b.rs'
 ```
 */
function unquoted({ text, }: {
  readonly text: string;
},): string {
  /**
   The quote Git wraps a path in.
   */
  const quote = '"';
  /**
   The path with a leading quote taken away.
   */
  const withoutLeading: string = text.startsWith(quote,) ? text.slice(quote.length,) : text;
  return withoutLeading.endsWith(quote,) ? withoutLeading.slice(
    0,
    -quote.length,
  ) : withoutLeading;
}
