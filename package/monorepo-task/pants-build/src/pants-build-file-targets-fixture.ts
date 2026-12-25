/**
 Reads the committed Pants `BUILD` files far enough to say what each task runs, which folders of the checkout each step
 writes and which files each `files` list holds. Test support of the suite beside it, which the mend of a task list was
 also worked out with.

 It reads the committed layout and evaluates nothing: a target is a call at the start of a line, its arguments sit one to
 a line, and a list is written on one line.

 @module
 */

import { listFilesWithGit, } from '@monochromatic-dev/test-harness-core/ts/list-files-with-git.ts';
import { readFile, } from 'node:fs/promises';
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
   Characters of the word being read.
   */
  const word: string[] = [];
  /**
   Whether a quote is open.
   */
  let quoted = false;
  for (let at = openedAt + opening.length; at < block.length; at += 1) {
    /**
     Current character.
     */
    const character = block[at] ?? '';
    if (!quoted) {
      if (character === ']') break;
      quoted = character === '"';
    }
    else if (character === '\\') {
      at += 1;
      word.push(
        character,
        block[at] ?? '',
      );
    }
    else if (character === '"') {
      words.push(word.join('',),);
      word.length = 0;
      quoted = false;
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
  return rest.slice(
    0,
    rest.indexOf('"',),
  );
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
  return rest.slice(
    0,
    rest.indexOf('"',),
  );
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
    block: block.replaceAll(
      `, ${argument}=[`,
      `,\n    ${argument}=[`,
    ),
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
  const kind = line.slice(
    0,
    bracket,
  );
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
  const opened = lines.flatMap(function opening(
    line: string,
    at: number,
  ) {
    return kindOpenedBy(line,) === '' ? [] : [at,];
  },);
  return opened.flatMap(function targetAt(
    from: number,
    index: number,
  ): readonly PantsTarget[] {
    /**
     This target's lines, up to the next target.
     */
    const block = lines.slice(
      from,
      opened[index + 1] ?? lines.length,
    )
      .join('\n',);
    /**
     The target's name.
     */
    const name = nameOf(block,);
    if (name === '') return [];
    /**
     Globs of `sources`, left out ones among them.
     */
    const globs = listAnywhereOf({
      block,
      argument: 'sources',
    },);
    /**
     Repository-relative form of a glob of this file.

     @param pattern - glob as written

     @returns glob from the repository root
     */
    function fromRoot(pattern: string,): string {
      return posix.join(
        folder,
        pattern,
      );
    }
    return [
      {
        address: `${folder}:${name}`,
        folder,
        kind: kindOpenedBy(lines[from] ?? '',),
        name,
        block,
        dependencies: listAnywhereOf({
          block,
          argument: 'execution_dependencies',
        },)
          .map(function full(written: string,) {
            return addressOf({
              folder,
              written,
            },);
          },),
        sources: globs.filter(function held(pattern: string,) {
          return !pattern.startsWith('!',);
        },)
          .map(fromRoot,),
        leftOut: globs.filter(function leftOutGlob(pattern: string,) {
          return pattern.startsWith('!',);
        },)
          .map(function withoutMark(pattern: string,) {
            return fromRoot(pattern.slice(1,),);
          },),
        invalidation: listAnywhereOf({
          block,
          argument: 'workspace_invalidation_sources',
        },)
          .map(fromRoot,),
        cacheScope: wordOf({
          block,
          argument: 'cache_scope',
        },),
        environment: wordOf({
          block,
          argument: 'environment',
        },),
        runnable: wordOf({
          block,
          argument: 'runnable',
        },),
        args: listAnywhereOf({
          block,
          argument: 'args',
        },),
      },
    ];
  },);
}

/**
 Every target of the `BUILD` files named.

 @param root - checkout's folder

 @param buildFiles - paths of its `BUILD` files, relative to `root`

 @returns targets by address

 @example
 ```ts
 await targetsOfBuildFiles({ root, buildFiles: ['package/a/b/BUILD',], },);
 ```
 */
export async function targetsOfBuildFiles({
  root,
  buildFiles,
}: {
  readonly root: string;
  readonly buildFiles: readonly string[];
},): Promise<ReadonlyMap<string, PantsTarget>> {
  /**
   The targets of each file.
   */
  const perFile = await Promise.all(buildFiles
    .map(async function targetsOfPath(path: string,) {
      return targetsOfFile({
        folder: path === 'BUILD' ? '' : path.slice(
          0,
          -'/BUILD'.length,
        ),
        text: await readFile(
          join(
            root,
            path,
          ),
          'utf8',
        ),
      },);
    },),);
  return new Map(perFile.flat()
    .map(function entry(target: PantsTarget,) {
      return [
        target.address,
        target,
      ] as const;
    },),);
}

/**
 Every target of every `BUILD` file of a checkout, the ones Pants reads: the root's and each under `package/`.

 The files are those Git tracks, so a new one counts once it is added. Git is
 asked rather than the folders walked: a walk below `package/` lists every
 folder of every build output and installed dependency.

 @param root - checkout's folder

 @returns targets by address

 @example
 ```ts
 await targetsOfCheckout(process.cwd());
 ```
 */
export async function targetsOfCheckout(root: string,): Promise<ReadonlyMap<string, PantsTarget>> {
  return await targetsOfBuildFiles({
    root,
    buildFiles: await listFilesWithGit({
      repositoryRoot: root,
      filesAskedFor: 'tracked',
      pathspecs: [
        'BUILD',
        ':(glob)package/**/BUILD',
        ':(exclude,glob)package/git-policy/cli.container-tests/fixtures/**',
      ],
    },),
  },);
}

//endregion Reading targets
