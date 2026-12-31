/**
 The targets a generated `BUILD` file declares, as far as the push checks read them: what each runs after, what it
 declares it reads, and what runs it.

 The reader reads the generated files' own regular shape and no other Python. This module runs inside the push-checks
 quick job, so it imports `node:` builtins and sibling modules only.

 @module
 */

import { posix, } from 'node:path';

//region One target

/**
 One target of a `BUILD` file, as far as this reader needs it.
 */
export type BuildTarget = {
  /**
   The word the target's declaration starts with, as `adhoc_tool` or `files`.
   */
  readonly kind: string;
  /**
   The addresses the target runs after.
   */
  readonly dependencies: readonly string[];
  /**
   The globs the target declares as inputs, relative to the folder of its `BUILD` file.
   */
  readonly inputs: readonly string[];
  /**
   What runs the target, or an empty string.
   */
  readonly runnable: string;
  /**
   The addresses of the programs the target declares it needs on the PATH, as `//:podman`.
   */
  readonly programs: readonly string[];
  /**
   The words the runnable is given.
   */
  readonly args: readonly string[];
  /**
   Whether the target's script runs the TypeScript compiler through the `tsrs-filter` wrapper, as almost every type
   check does.
   */
  readonly runsCompilerWrapper: boolean;
  /**
   The targets the target starts through a Pants goal of its own.
   */
  readonly invokes: readonly string[];
  /**
   The target's own text, from the line that opens it to the next target's.
   */
  readonly text: string;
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
 The first quoted word after one argument's name, which is how a target names itself and what runs it.

 @param block - the target's own text

 @param argument - the argument's name

 @returns the word, or an empty string

 @example
 ```ts
 wordOfArgument({ block: 'adhoc_tool(name="build")', argument: 'name' }); // 'build'
 ```
 */
function wordOfArgument({
  block,
  argument,
}: {
  readonly block: string;
  readonly argument: string;
},): string {
  /**
   What opens the argument's value.
   */
  const opening = `${argument}="`;
  /**
   Where the value begins.
   */
  const openedAt = block.indexOf(opening,);
  if (openedAt === (-1)) return '';
  /**
   The text from the value's first character on.
   */
  const rest = block.slice(openedAt + opening.length,);
  return rest.slice(
    0,
    rest.indexOf('"',),
  );
}

/**
 The word a target's script names the TypeScript compiler's wrapper by.
 */
const COMPILER_WRAPPER_WORD = "'tsrs-filter'";

/**
 The end of the argument that names the wrapper by its file, as a target does that starts it without a script.
 */
const COMPILER_WRAPPER_FILE = '/tsrs-filter.ts"';

/**
 The runnable of a target that runs Pants.
 */
const PANTS_RUNNABLE = '//:pants';

/**
 The targets one target starts through Pants, read from the addresses among its arguments.

 @param block - the target's own text

 @param runnable - what runs the target

 @returns each address, none for a target that runs something else

 @example
 ```ts
 invokedBy({ block: 'args=["export-codegen", "//package/a/b:lint"]', runnable: '//:pants' }); // ['//package/a/b:lint']
 ```
 */
function invokedBy({
  block,
  runnable,
}: {
  readonly block: string;
  readonly runnable: string;
},): readonly string[] {
  if (runnable !== PANTS_RUNNABLE) return [];
  return listOf({
    block,
    argument: 'args',
  },)
    .filter(function isAddress(word: string,): boolean {
      return word.startsWith('//',) && word.includes(':',);
    },);
}

/**
 Each file text already read, so repeated reads of one `BUILD` file parse it once.
 */
const TARGETS_BY_TEXT = new Map<string, ReadonlyMap<string, BuildTarget>>();

/**
 Every target one `BUILD` file declares, by name.

 @param text - the file's text

 @returns each named target

 @example
 ```ts
 targetsIn('files(name="sources", sources=["**"])\n').get('sources');
 ```
 */
export function targetsIn(text: string,): ReadonlyMap<string, BuildTarget> {
  /**
   The targets of this text when it was read before.
   */
  const cached = TARGETS_BY_TEXT.get(text,);
  if (cached !== undefined) return cached;
  /**
   The targets read now.
   */
  const targets = readTargetsIn(text,);
  TARGETS_BY_TEXT.set(
    text,
    targets,
  );
  return targets;
}

/**
 Reads every target one `BUILD` file declares, by name, without the cache.

 @param text - the file's text

 @returns each named target
 */
function readTargetsIn(text: string,): ReadonlyMap<string, BuildTarget> {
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
    const name = wordOfArgument({
      block,
      argument: 'name',
    },);
    if (name === '') continue;
    /**
     What runs the target.
     */
    const runnable = wordOfArgument({
      block,
      argument: 'runnable',
    },);
    targets.set(
      name,
      {
        // The block starts where `TARGET_START` matched, so its first bracket ends the declaration's own word.
        kind: block.slice(
          0,
          block.indexOf('(',),
        ),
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
        runnable,
        programs: listOf({
          block,
          argument: 'runnable_dependencies',
        },),
        runsCompilerWrapper: block.includes(COMPILER_WRAPPER_WORD,) || block.includes(COMPILER_WRAPPER_FILE,),
        invokes: invokedBy({
          block,
          runnable,
        },),
        args: listOf({
          block,
          argument: 'args',
        },),
        text: block,
      },
    );
  }
  return targets;
}

//endregion One target

//region Following what a target runs after

/**
 One target address as the folder of its `BUILD` file and its name.
 */
export type TargetAddress = {
  /**
   The folder, empty for the root.
   */
  readonly folder: string;
  /**
   The target's name.
   */
  readonly name: string;
};

/**
 One target address read.

 @param from - the folder of the `BUILD` file that names the address

 @param address - `:name`, or `//folder:name`

 @returns the folder, empty for the root, and the target's name

 @throws {@link Error} when the text holds no colon

 @example
 ```ts
 addressOf({ from: 'package/a/b', address: ':build' }); // { folder: 'package/a/b', name: 'build' }
 ```
 */
export function addressOf({
  from,
  address,
}: {
  readonly from: string;
  readonly address: string;
},): TargetAddress {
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
 One target reached from some others, with the folder whose `BUILD` file declares it.
 */
export type ReachedTarget = {
  /**
   The folder, empty for the root.
   */
  readonly folder: string;
  /**
   The target.
   */
  readonly target: BuildTarget;
};

/**
 Some targets and every target they run after, each once.

 @param starts - the targets to start from

 @param targetsOf - reads the targets of one folder's `BUILD` file

 @param followsInvoked - whether the targets a target starts through a Pants goal of its own are reached too

 @returns each target reached

 @throws {@link Error} when an address names no target, so a renamed target can never pass as one that reads nothing

 @example
 ```ts
 targetsReachedFrom({ starts: [{ folder: 'package/a/b', name: 'test.unit' }], targetsOf });
 ```
 */
export function targetsReachedFrom({
  starts,
  targetsOf,
  followsInvoked = false,
}: {
  readonly starts: readonly TargetAddress[];
  readonly targetsOf: (folder: string,) => ReadonlyMap<string, BuildTarget>;
  readonly followsInvoked?: boolean;
},): readonly ReachedTarget[] {
  /**
   The targets reached so far.
   */
  const reached: ReachedTarget[] = [];
  /**
   The targets followed so far.
   */
  const followed = new Set<string>();
  /**
   The targets still to follow.
   */
  const pending: TargetAddress[] = [...starts,];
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
     The target the address names.
     */
    const target = targetsOf(next.folder,)
      .get(next.name,);
    if (target === undefined) throw new Error(`no target ${key} in its BUILD file`,);
    reached.push({
      folder: next.folder,
      target,
    },);
    for (const dependency of followsInvoked
      ? [
        ...target.dependencies,
        ...target.invokes,
      ]
      : target.dependencies) {
      pending.push(addressOf({
        from: next.folder,
        address: dependency,
      },),);
    }
  }
  return reached;
}

/**
 Every glob some targets and everything they run after declare as input, as repository-relative globs.

 @param starts - the targets to start from

 @param targetsOf - reads the targets of one folder's `BUILD` file

 @returns each glob once

 @throws {@link Error} when an address names no target

 @example
 ```ts
 closureInputsOf({ starts: [{ folder: 'package/a/b', name: 'test.unit' }], targetsOf });
 ```
 */
export function closureInputsOf({
  starts,
  targetsOf,
}: {
  readonly starts: readonly TargetAddress[];
  readonly targetsOf: (folder: string,) => ReadonlyMap<string, BuildTarget>;
},): readonly string[] {
  return [
    ...new Set(targetsReachedFrom({
      starts,
      targetsOf,
    },)
      .flatMap(function inputsOfReached({
        folder,
        target,
      }: ReachedTarget,): readonly string[] {
        return target.inputs
          .map(function fromRoot(glob: string,): string {
            return posix.join(
              folder,
              glob,
            );
          },);
      },),),
  ];
}

//endregion Following what a target runs after
