/**
 Reads the committed Pants `BUILD` files far enough to say what each task runs, which folders of the checkout each step
 writes and which files each `files` list holds. Test support of the suite beside it, which the mend of a task list was
 also worked out with.

 It reads the committed layout and evaluates nothing: a target is a call at the start of a line, its arguments sit one to
 a line, and a list is written on one line.

 @module
 */

import {
  spawnSync,
} from 'node:child_process';
import { readFileSync, } from 'node:fs';
import {
  join,
  posix,
} from 'node:path';

//region Reading targets

/**
 One target of a `BUILD` file.
 */
export type PantsTarget = {
  /**
   `package/a/b:name`, or `:name` for the repository root.
   */
  readonly address: string;
  readonly folder: string;
  /**
   The call that declares it, such as `files` or `adhoc_tool`.
   */
  readonly kind: string;
  readonly name: string;
  /**
   The whole declaration.
   */
  readonly block: string;
  /**
   Addresses of `execution_dependencies`, written as {@link PantsTarget.address} writes them.
   */
  readonly dependencies: readonly string[];
  /**
   Repository-relative globs a `files` list holds.
   */
  readonly sources: readonly string[];
  /**
   Repository-relative globs a `files` list leaves out, written there with a `!`.
   */
  readonly leftOut: readonly string[];
  /**
   Repository-relative globs of `workspace_invalidation_sources`.
   */
  readonly invalidation: readonly string[];
  readonly cacheScope: string;
  readonly environment: string;
  readonly runnable: string;
  readonly args: readonly string[];
};

/**
 Every double-quoted word of one list argument.

 @param block - target's declaration

 @param argument - argument's name

 @returns words with their escapes as written, or none when the target has no such argument
 */
function listOf({
  block,
  argument,
}: {
  readonly block: string;
  readonly argument: string;
},): readonly string[] {
  /**
   Where the list opens.
   */
  const opening = `    ${argument}=[`;
  /**
   Position of the opening line.
   */
  const openedAt = block.indexOf(opening,);
  if (openedAt === (-1)) return [];
  /**
   Words read so far.
   */
  const words: string[] = [];
  /**
   Characters of the word being read, or none between words.
   */
  let word: string[] | undefined;
  for (let at = openedAt + opening.length; at < block.length; at += 1) {
    /**
     Current character.
     */
    const character = block[at] ?? '';
    if (word === undefined) {
      if (character === ']') break;
      if (character === '"') word = [];
    }
    else if (character === '\\') {
      at += 1;
      word.push(character, block[at] ?? '',);
    }
    else if (character === '"') {
      words.push(word.join('',),);
      word = undefined;
    }
    else {
      word.push(character,);
    }
  }
  return words;
}

/**
 Quoted value of one string argument.

 @param block - target's declaration

 @param argument - argument's name

 @returns value, or an empty string when the target has no such argument
 */
function wordOf({
  block,
  argument,
}: {
  readonly block: string;
  readonly argument: string;
},): string {
  /**
   What opens the argument's line.
   */
  const opening = `    ${argument}="`;
  /**
   Position of the opening line.
   */
  const openedAt = block.indexOf(opening,);
  if (openedAt === (-1)) return '';
  /**
   Text from the value's first character on.
   */
  const rest = block.slice(openedAt + opening.length,);
  return rest.slice(0, rest.indexOf('"',),);
}

/**
 Name of a target declared on one line, such as `files(name="sources", sources=["**"])`, or on its own line.

 @param block - target's declaration

 @returns name, or an empty string
 */
function nameOf(block: string,): string {
  /**
   What opens the name.
   */
  const opening = 'name="';
  /**
   Position of the name.
   */
  const openedAt = block.indexOf(opening,);
  if (openedAt === (-1)) return '';
  /**
   Text from the name on.
   */
  const rest = block.slice(openedAt + opening.length,);
  return rest.slice(0, rest.indexOf('"',),);
}

/**
 Words of a list argument of a target, whether it is written on its own line or in a one-line target.

 @param block - target's declaration

 @param argument - argument's name

 @returns words of the list
 */
function listAnywhereOf({
  block,
  argument,
}: {
  readonly block: string;
  readonly argument: string;
},): readonly string[] {
  return listOf({
    block: block.replaceAll(`, ${argument}=[`, `,\n    ${argument}=[`,),
    argument,
  },);
}

/**
 Whether a line opens a target: a lowercase call at the start of the line.

 @param line - line without its ending

 @returns kind of the target, or an empty string
 */
function kindOpenedBy(line: string,): string {
  /**
   Position of the call's bracket.
   */
  const bracket = line.indexOf('(',);
  if (bracket <= 0) return '';
  /**
   Text before the bracket.
   */
  const kind = line.slice(0, bracket,);
  for (const character of kind) {
    if (!(((character >= 'a') && (character <= 'z')) || (character === '_'))) return '';
  }
  return kind;
}

/**
 Full address of a dependency.

 @param folder - folder of the `BUILD` file that names it

 @param written - address as written

 @returns address as {@link PantsTarget.address} writes it
 */
function addressOf({
  folder,
  written,
}: {
  readonly folder: string;
  readonly written: string;
},): string {
  return written.startsWith('//',) ? written.slice('//'.length,) : `${folder}${written}`;
}

/**
 Every target of one `BUILD` file.

 @param folder - package folder, empty for the repository root

 @param text - file's text

 @returns named targets
 */
function targetsOfFile({
  folder,
  text,
}: {
  readonly folder: string;
  readonly text: string;
},): readonly PantsTarget[] {
  /**
   Lines of the file.
   */
  const lines = text.split('\n',);
  /**
   Where each target opens.
   */
  const opened = lines.flatMap(function opening(line: string, at: number,) {
    return kindOpenedBy(line,) === '' ? [] : [at,];
  },);
  return opened.flatMap(function targetAt(from: number, index: number,): readonly PantsTarget[] {
    /**
     This target's lines, up to the next target.
     */
    const block = lines.slice(from, opened[index + 1] ?? lines.length,)
      .join('\n',);
    /**
     The target's name.
     */
    const name = nameOf(block,);
    if (name === '') return [];
    /**
     Globs of `sources`, left out ones among them.
     */
    const globs = listAnywhereOf({ block, argument: 'sources', },);
    /**
     Repository-relative form of a glob of this file.
     */
    function fromRoot(glob: string,): string {
      return posix.join(folder, glob,);
    }
    return [
      {
        address: `${folder}:${name}`,
        folder,
        kind: kindOpenedBy(lines[from] ?? '',),
        name,
        block,
        dependencies: listAnywhereOf({ block, argument: 'execution_dependencies', },)
          .map(function full(written: string,) {
            return addressOf({ folder, written, },);
          },),
        sources: globs.filter(function held(glob: string,) {
          return !glob.startsWith('!',);
        },)
          .map(fromRoot,),
        leftOut: globs.filter(function leftOutGlob(glob: string,) {
          return glob.startsWith('!',);
        },)
          .map(function withoutMark(glob: string,) {
            return fromRoot(glob.slice(1,),);
          },),
        invalidation: listAnywhereOf({ block, argument: 'workspace_invalidation_sources', },)
          .map(fromRoot,),
        cacheScope: wordOf({ block, argument: 'cache_scope', },),
        environment: wordOf({ block, argument: 'environment', },),
        runnable: wordOf({ block, argument: 'runnable', },),
        args: listAnywhereOf({ block, argument: 'args', },),
      },
    ];
  },);
}

/**
 Every target of every tracked `BUILD` file of a checkout.

 @param root - checkout's folder

 @returns targets by address

 @throws Error when Git cannot list the files
 */
export function targetsOfCheckout(root: string,): ReadonlyMap<string, PantsTarget> {
  /**
   Tracked `BUILD` files.
   */
  const listed = spawnSync('git', ['ls-files', 'BUILD', '*/BUILD',], {
    cwd: root,
    encoding: 'utf8',
  },);
  if (listed.status !== 0) throw new Error(`git ls-files failed: ${listed.stderr}`,);
  return new Map(listed.stdout.split('\n',)
    .filter(function isPath(path: string,) {
      return path !== '';
    },)
    .flatMap(function targetsOfPath(path: string,) {
      return targetsOfFile({
        folder: path === 'BUILD' ? '' : path.slice(0, -'/BUILD'.length,),
        text: readFileSync(join(root, path,), 'utf8',),
      },);
    },)
    .map(function entry(target: PantsTarget,) {
      return [target.address, target,] as const;
    },),);
}

//endregion Reading targets
