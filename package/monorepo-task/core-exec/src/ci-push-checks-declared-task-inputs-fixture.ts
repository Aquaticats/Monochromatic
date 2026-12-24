/**
 What a Pants task declares it reads, as the generated `BUILD` files say it: the test support of the catalogue's
 coverage suite.

 The reader follows `execution_dependencies` from the task's target and collects every `sources` and
 `workspace_invalidation_sources` glob on the way. It reads the generated files' own regular shape and no other Python,
 and it throws on an address it cannot find, so a renamed target can never pass as a task that reads nothing.

 @module
 */

import { readFile, } from 'node:fs/promises';
import {
  join,
  posix,
} from 'node:path';

/**
 One target of a `BUILD` file, as far as this reader needs it.
 */
type BuildTarget = {
  /**
   The addresses the target runs after.
   */
  readonly dependencies: readonly string[];
  /**
   The globs the target declares as inputs, relative to the folder of its `BUILD` file.
   */
  readonly inputs: readonly string[];
};

/**
 Where a target starts in a generated `BUILD` file: a call at the start of a line.
 */
// oxlint-disable-next-line no-restricted-syntax/no-regex -- one anchored word and a bracket at a line start, linear over the file.
const TARGET_START = /^[A-Za-z_]\w*\(/gmu;

/**
 One double-quoted word of a list.
 */
// oxlint-disable-next-line no-restricted-syntax/no-regex -- a quoted word with its escapes, two alternatives that share no first character, so linear.
const QUOTED_WORD = /"(?<word>(?:[^"\\]|\\.)*)"/gu;

/**
 The words of one list argument of a target.

 @param block - the target's own text

 @param argument - the argument's name

 @returns each quoted word of the list, or none when the target holds no such argument

 @example
 ```ts
 listOf({ block: 'files(sources=["a"])', argument: 'sources' }); // ['a']
 ```
 */
function listOf({
  block,
  argument,
}: {
  readonly block: string;
  readonly argument: string;
},): readonly string[] {
  /**
   Where the argument's list opens.
   */
  const opened = block.indexOf(`${argument}=[`,);
  if (opened === (-1)) return [];
  /**
   The list's own text, which holds no bracket of its own in a generated file.
   */
  const list = block.slice(
    opened,
    block.indexOf(
      ']',
      opened,
    ),
  );
  return [...list.matchAll(QUOTED_WORD,),].map(function wordOf(found,): string {
    return found.groups
      ?.word
      ?? '';
  },);
}

/**
 Every target one `BUILD` file declares, by name.

 @param text - the file's text

 @returns each named target

 @example
 ```ts
 targetsIn('files(name="sources", sources=["**"])\n').get('sources');
 ```
 */
function targetsIn(text: string,): ReadonlyMap<string, BuildTarget> {
  /**
   Where each target's text starts.
   */
  const starts = [...text.matchAll(TARGET_START,),].map(function startOf(found,): number {
    return found.index;
  },);
  /**
   The named targets read so far.
   */
  const targets = new Map<string, BuildTarget>();
  for (const [at, start,] of starts.entries()) {
    /**
     This target's own text, up to the next one.
     */
    const block = text.slice(
      start,
      starts[at + 1] ?? text.length,
    );
    /**
     The target's name, which its address ends with.
     */
    // oxlint-disable-next-line no-restricted-syntax/no-regex -- a literal lead and one negated class, linear over the block.
    const name = /name="(?<name>[^"]+)"/u.exec(block,)
      ?.groups
      ?.name;
    if (name === undefined) continue;
    targets.set(
      name,
      {
        dependencies: listOf({
          block,
          argument: 'execution_dependencies',
        },),
        inputs: [
          ...listOf({
            block,
            argument: 'sources',
          },),
          ...listOf({
            block,
            argument: 'workspace_invalidation_sources',
          },),
        ].filter(function isIncluded(glob: string,): boolean {
          return !glob.startsWith('!',);
        },),
      },
    );
  }
  return targets;
}

/**
 One target address as the folder of its `BUILD` file and its name.

 @param from - the folder of the `BUILD` file that names the address

 @param address - `:name`, or `//folder:name`

 @returns the folder, empty for the root, and the target's name

 @example
 ```ts
 addressOf({ from: 'package/a/b', address: ':build' }); // { folder: 'package/a/b', name: 'build' }
 ```
 */
function addressOf({
  from,
  address,
}: {
  readonly from: string;
  readonly address: string;
},): {
  readonly folder: string;
  readonly name: string;
} {
  /**
   Where the folder ends and the target's name begins.
   */
  const colon = address.indexOf(':',);
  if (colon === (-1)) throw new Error(`not a target address: ${address}`,);
  return {
    folder: address.startsWith('//',) ? address.slice(
      '//'.length,
      colon,
    ) : from,
    name: address.slice(colon + 1,),
  };
}

/**
 Every glob a set of tasks declares as input, as repository-relative globs.

 @param root - the checkout's own folder

 @param tasks - task addresses as the workflow writes them, such as `//package/logger/core:test:unit`

 @returns each glob once

 @throws {@link Error} when a task or one of its dependencies names no target

 @example
 ```ts
 await declaredInputsOf({ root, tasks: ['//package/logger/core:build'] });
 ```
 */
export async function declaredInputsOf({
  root,
  tasks,
}: {
  readonly root: string;
  readonly tasks: readonly string[];
},): Promise<readonly string[]> {
  /**
   Each `BUILD` file's targets, read once.
   */
  const files = new Map<string, ReadonlyMap<string, BuildTarget>>();
  /**
   The globs collected so far.
   */
  const globs = new Set<string>();
  /**
   The targets followed so far.
   */
  const followed = new Set<string>();
  /**
   The targets still to follow. A task's own name joins its parts with a dot in its target's name.
   */
  const pending = tasks.map(function targetOfTask(task: string,): {
    readonly folder: string;
    readonly name: string;
  } {
    /**
     The task's address, whose name may hold further colons.
     */
    const address = addressOf({
      from: '',
      address: task,
    },);
    return {
      folder: address.folder,
      name: address.name
        .replaceAll(
        ':',
        '.',
        ),
    };
  },);
  while (pending.length > 0) {
    /**
     The next target to read.
     */
    const next = pending.pop();
    if (next === undefined) break;
    /**
     The target's full name, which is how it is remembered as followed.
     */
    const key = `${next.folder}:${next.name}`;
    if (followed.has(key,)) continue;
    followed.add(key,);
    /**
     The targets of this folder's `BUILD` file.
     */
    let targets = files.get(next.folder,);
    if (targets === undefined) {
      // oxlint-disable-next-line eslint/no-await-in-loop -- the walk learns which file to read next from the one it just read.
      targets = targetsIn(await readFile(
        join(
          root,
          next.folder,
          'BUILD',
        ),
        'utf8',
      ),);
      files.set(
        next.folder,
        targets,
      );
    }
    /**
     The target the address names.
     */
    const target = targets.get(next.name,);
    if (target === undefined) throw new Error(`no target ${key} in its BUILD file`,);
    for (const glob of target.inputs) {
      globs.add(posix.join(
        next.folder,
        glob,
      ),);
    }
    for (const dependency of target.dependencies) {
      pending.push(addressOf({
        from: next.folder,
        address: dependency,
      },),);
    }
  }
  return [...globs,];
}
