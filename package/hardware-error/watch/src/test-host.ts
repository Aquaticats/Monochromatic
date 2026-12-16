// A host recorded as text: every path a reader asks for is answered from a folder of strings, so a test
// exercises the same readers the watcher runs without touching this machine's files.
//
// The recording is keyed by path and holds the text each file would return. A folder exists when some
// recorded path sits under it, which is enough for every reader here: each one lists a folder and then
// reads a named file inside it.

import {
  found,
  NOT_FOUND,
  type Found,
} from './found.ts';
import type {
  TreeEntry,
  TreeReader,
} from './read-tree.ts';

/**
 A recorded host's files, and the reader that answers from them.
 */
export type RecordedHost = {
  /**
   The files, keyed by the path a reader asks for.
   */
  readonly files: Readonly<Record<string, string>>;
  /**
   The reader the watcher takes.
   */
  readonly tree: TreeReader;
};

/**
 Builds one entry per child name of a folder, sorted as the live reader sorts them.
 
 @param files - the recorded files
 
 @param folder - the folder whose children are wanted
 
 @returns one entry per child, folders first by name

 @example
 ```ts
 childrenOf({ files: { '/sys/a/b': '1' }, folder: '/sys/a', },); // [{ name: 'b', isDirectory: true }]
 ```
 */
function childrenOf({
  files,
  folder,
}: Readonly<{
  files: Readonly<Record<string, string>>;
  folder: string;
}>): readonly TreeEntry[] {
  /**
   The prefix every child's path begins with.
   */
  const prefix = folder.endsWith('/',) ? folder : `${folder}/`;
  /**
   One entry per child name seen so far.
   */
  const seen = new Map<string, TreeEntry>();
  for (const path of Object.keys(files,)) {
    if (!path.startsWith(prefix,)) continue;
    /**
     The rest of the path after the folder, whose first segment is the child's name.
     */
    const rest = path.slice(prefix.length,);
    if (rest === '') continue;
    /**
     The child's own name, which ends at the first separator.
     */
    const name = rest.split('/',)[0] ?? rest;
    seen.set(
      name,
      {
        name,
        isDirectory: rest.includes('/',),
      },
    );
  }
  return [...seen.values(),]
    .toSorted(function byName(
      left: TreeEntry,
      right: TreeEntry,
    ): number {
      return left.name < right.name ? -1 : left.name > right.name ? 1 : 0;
    },);
}

/**
 Wraps a recording as the reader the watcher takes.
 
 @param files - the recorded files, keyed by path
 
 @returns the reader and the recording it answers from

 @example
 ```ts
 const host = recordedHost({ '/proc/interrupts': 'MCE: 0 0 x\n', },);
 await host.tree.read('/proc/interrupts',); // { found: true, value: 'MCE: 0 0 x\n' }
 ```
 */
export function recordedHost(files: Readonly<Record<string, string>>,): RecordedHost {
  return {
    files,
    tree: {
      read: function read(path: string,): Promise<Found<string>> {
        return Promise.resolve(
          Object.hasOwn(
            files,
            path,
          ) ? found(files[path] ?? '',) : NOT_FOUND,
        );
      },
      list: function list(path: string,): Promise<Found<readonly TreeEntry[]>> {
        /**
         The folder's recorded children.
         */
        const children = childrenOf({
          files,
          folder: path,
        },);
        return Promise.resolve(found(children,),);
      },
      exists: function exists(path: string,): Promise<boolean> {
        if (Object.hasOwn(
          files,
          path,
        )) return Promise.resolve(true,);
        /**
         The folder's recorded children, which say whether the folder exists.
         */
        const children = childrenOf({
          files,
          folder: path,
        },);
        return Promise.resolve(children.length > 0,);
      },
    },
  };
}
