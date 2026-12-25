/**
 Which files of the checkout each step of a task writes, which of them a `files` list holds, and which steps a task
 runs. Test support of the suite beside it.

 Why it matters: Pants lists a `files` target's matches while it resolves a task's `execution_dependencies`, and reads
 them one by one while the other dependencies run. A build step among them that deletes and writes a listed file ends the
 task with `must have 1 file, but it had 0 files`
 (`doc/troubleshooting/pants-reads-a-listed-file-after-the-build-step-beside-it-deleted-it.md`).

 @module
 */

import { readFile, } from 'node:fs/promises';
import {
  join,
  posix,
} from 'node:path';

import type { PantsTarget, } from './pants-build-file-targets-fixture.ts';

//region What a step writes

/**
 The folder the shared Oxlint configuration is built into by a step that calls `ensureOxlintConfig()`.
 */
const OXLINT_CONFIG_BUILD = 'package/config/oxlint/dist/final/node/**';

/**
 Shared Rolldown configurations a package re-exports, and the folder each writes.
 */
const SHARED_ROLLDOWN_FOLDERS = [
  [
    'config-rolldown/.node.ts\'',
    'dist/final/node',
  ],
  [
    'config-rolldown/.client.ts\'',
    'dist/client',
  ],
  [
    'config-rolldown/.ts\'',
    'dist/final/neutral',
  ],
] as const;

/**
 Parts of a package's `sources` list that name no file a generator writes.
 */
const NOT_GENERATED = [
  '/dist/**',
  '/target/**',
  '/bundle/**',
] as const;

/**
 What a build step's script writes, where it is less than its package's whole `dist`. A script is named by its first
 argument; an inline script by its target's address. A build step this does not name is taken to write all of `dist`, so a
 new kind of build step is over-reported and never missed.
 */
const SCRIPT_FOLDERS: ReadonlyMap<string, readonly string[]> = new Map<string, readonly string[]>([
  [
    // The whole-site build of `package/ssg/aquati.cat`: its bundles, and the pages and assets around them.
    'src/build/build-the-site.ts',
    [
      'dist',
      'dist/client',
      'dist/final/node',
    ],
  ],
  [
    'bin/build-rust-library.ts',
    ['dist/native',],
  ],
  [
    'dist/tools/build-stage.mjs',
    ['dist/app',],
  ],
  // Builds a container image and writes no file of the checkout.
  [
    'src/build-image.ts',
    [],
  ],
  [
    'package/done/variant-postcss:build.css',
    ['dist/css',],
  ],
  [
    'package/done/variant-postcss:_build.js_step_0',
    ['dist/css',],
  ],
],);

/**
 Script by which an Electron app package builds its whole app beside `dist/`, naming the folders it replaces.
 */
const WHOLE_APP_BUILD = 'src/build-the-app.ts';

/**
 Words of which an inline script holds at least one if it writes, or starts a program that does.
 */
const WRITING_WORDS = [
  'writeFile',
  'rmSync',
  'cpSync',
  'copyFile',
  'rename',
  'mkdir',
  'execFileSync',
  'spawn',
  'runWorkspaceNode',
] as const;

/**
 Programs whose writes a list cannot hold: Pants ignores Cargo's `target` and Gradle's `build`, and the rest write a lock
 file in place or nothing in the checkout.
 */
const UNLISTABLE_WRITERS = new Set([
  '//:cargo',
  '//:cargo-shadow',
  '//:cp',
  '//:mkdir',
  '//:sh',
],);

/**
 First quoted value after one of some openings.

 @param text - source text

 @param openings - what may stand before the opening quote

 @returns value, or an empty string
 */
function quotedAfter({
  text,
  openings,
}: {
  readonly text: string;
  readonly openings: readonly string[];
},): string {
  for (const opening of openings) {
    /**
     Position of this opening.
     */
    const openedAt = text.indexOf(opening,);
    if (openedAt !== (-1)) {
      /**
       Text from the value's first character on.
       */
      const rest = text.slice(openedAt + opening.length,);
      return rest.slice(
        0,
        rest.indexOf('\'',),
      );
    }
  }
  return '';
}

/**
 Folder a Rolldown configuration writes, from its own `outputDir` or `dir`, else from the shared configuration it
 re-exports.

 @param config - configuration's text

 @param path - configuration's repository-relative path, for the message

 @returns folder relative to the package

 @throws Error when neither says where the build writes
 */
function rolldownFolderOf({
  config,
  path,
}: {
  readonly config: string;
  readonly path: string;
},): string {
  /**
   Folder the configuration names itself.
   */
  const named = quotedAfter({
    text: config,
    openings: [
      'outputDir: \'',
      'dir: \'',
    ],
  },);
  if (named !== '') return named;
  /**
   Folder it names inside the folder a whole build collects in, which is `dist/` for a step run by itself.
   */
  const collected = quotedAfter({
    text: config,
    openings: ['join(ELECTRON_BUILD_FOLDER, \'',],
  },);
  if (collected !== '') return `dist/${collected}`;
  /**
   The shared configuration it re-exports.
   */
  const shared = SHARED_ROLLDOWN_FOLDERS.find(function reExported([specifier,],) {
    return config.includes(specifier,);
  },);
  if (shared === undefined) throw new Error(`${path} does not say which folder its build writes`,);
  return shared[1];
}

/**
 Whether a target belongs to a task that builds or generates.

 @param name - target's name

 @returns whether the name is a build or generator task's, or one of its steps'

 @example
 ```ts
 isBuildStepName('_build_step_0',); // true
 ```
 */
export function isBuildStepName(name: string,): boolean {
  // `buildAndLint` and `buildAndTest` start with the word too and only order or check, so a separator follows it here.
  return (name === 'build')
    || [
      'build.',
      '_build.',
      '_build_',
      'watch.build',
      '_watch.build',
      'generate.',
      '_generate.',
    ]
      .some(function opens(start,) {
        return name.startsWith(start,);
      },);
}

/**
 Whether a target's process does nothing, as the steps that only order others do.

 @param target - target

 @returns whether it runs `node -e ""`

 @example
 ```ts
 doesNothing(target,); // true for `node -e ""`
 ```
 */
export function doesNothing(target: PantsTarget,): boolean {
  return (target.runnable === '//:node') && (target.args
    .length
    === 2)
    && (target.args[0] === '-e')
    && (target.args[1] === '');
}

/**
 The globs of the checkout's files one target's own process writes, as far as a `files` list could hold them: build
 output folders and generated files. Folders Pants ignores, Cargo's `target` among them, are left out.

 @param target - target

 @param targets - every target, for the package's own `sources` list

 @param root - checkout's folder, for the configurations that name an output folder

 @returns repository-relative globs, none for a target that writes no such file

 @throws Error when a build's configuration does not say where it writes

 @example
 ```ts
 await writtenBy({ target, targets, root: process.cwd(), },); // ['package/a/b/dist/final/node/**']
 ```
 */
export async function writtenBy({
  target,
  targets,
  root,
}: {
  readonly target: PantsTarget;
  readonly targets: ReadonlyMap<string, PantsTarget>;
  readonly root: string;
},): Promise<readonly string[]> {
  if ((target.kind === 'files') || (target.environment !== 'workspace')
    || doesNothing(target,)) return [];
  if (target.block
    .includes('ensureOxlintConfig()',)) return [OXLINT_CONFIG_BUILD,];
  /**
   Repository-relative form of a path of this package.

   @param path - path from the package folder

   @returns path from the repository root
   */
  function inPackage(path: string,): string {
    return posix.join(
      target.folder,
      path,
    );
  }
  /**
   Reads one file of the package.

   @param path - path from the package folder

   @returns the file's text
   */
  async function textOf(path: string,): Promise<string> {
    return await readFile(
      join(
        root,
        target.folder,
        path,
      ),
      'utf8',
    );
  }
  if ((target.runnable === '//:rolldown')
    || target.args
      .some(function isRolldown(argument,) {
        return argument.endsWith('rolldown/bin/cli.mjs',);
      },)) {
    /**
     Configuration the build reads.
     */
    const config = target.args[target.args
      .indexOf('--config',)
      + 1] ?? '';
    return [`${inPackage(rolldownFolderOf({
      config: await textOf(config,),
      path: inPackage(config,),
    },),)}/**`,];
  }
  if (target.runnable === '//:rm') {
    return target.args
      .filter(function isPath(argument,) {
        return !argument.startsWith('-',);
      },)
      .map(function folderGlob(folder,) {
        return `${inPackage(folder,)}/**`;
      },);
  }
  if (target.block
    .includes('for (const path of [',)
    && target.block
      .includes('rmSync(path',)) {
    /**
     The bracketed list of the folders the cleanup removes.
     */
    const list = target.block
      .slice(target.block
        .indexOf('for (const path of [',),);
    return list.slice(
      list.indexOf('[',) + 1,
      list.indexOf(']',),
    )
      .split(',',)
      .map(function folderGlob(quoted,) {
        return `${inPackage(quoted.trim()
          .slice(
            1,
            -1,
          ),)}/**`;
      },);
  }
  if (target.runnable === '//:tsrs') {
    /**
     Project the compiler is given.
     */
    const project = target.args[target.args
      .indexOf('--project',)
      + 1] ?? '';
    if (!project.endsWith('.json',)) return [];
    /**
     Output folder the project names.
     */
    const opening = `"outDir": "\${configDir}/`;
    /**
     The project's text.
     */
    const text = await textOf(project,);
    /**
     Position of the output folder.
     */
    const openedAt = text.indexOf(opening,);
    if (openedAt === (-1)) return [];
    /**
     Text from the folder on.
     */
    const rest = text.slice(openedAt + opening.length,);
    return [`${inPackage(rest.slice(
      0,
      rest.indexOf('"',),
    ),)}/**`,];
  }
  if (!isBuildStepName(target.name,)) return [];
  if (target.name
    .includes('generate',)
    || (target.args[0] ?? '').startsWith('src/generate-',)) {
    if (target.args
      .includes('--check',)) return [];
    // A package's `sources` list leaves out exactly what its generators write.
    return (targets.get(`${target.folder}:sources`,)
      ?.leftOut
      ?? []).filter(function isGenerated(glob,) {
        return !NOT_GENERATED.some(function ends(end,) {
          return glob.endsWith(end,);
        },);
      },);
  }
  if (UNLISTABLE_WRITERS.has(target.runnable,)) return [];
  if (target.args[0] === WHOLE_APP_BUILD) {
    /**
     The script's text from the list of folders the build replaces on.
     */
    const owned = (await textOf(WHOLE_APP_BUILD,)).split('ownedFolders: [',)[1];
    if (owned === undefined) throw new Error(`${inPackage(WHOLE_APP_BUILD,)} does not list the folders it replaces`,);
    return owned.slice(
      0,
      owned.indexOf(']',),
    )
      .split(',',)
      .map(function unquoted(quoted,) {
        return quoted.trim()
          .slice(
            1,
            -1,
          );
      },)
      .filter(function isNamed(folder,) {
        return folder !== '';
      },)
      .map(function folderGlob(folder,) {
        return `${inPackage(`dist/${folder}`,)}/**`;
      },);
  }
  /**
   The script the step runs, or its own address for an inline one.
   */
  const inline = (target.args[0] ?? '').startsWith('--input-type',);
  if (inline && (!WRITING_WORDS.some(function isIn(word,) {
    return target.block
      .includes(word,);
  },))) return [];
  return (SCRIPT_FOLDERS.get(inline ? target.address : (target.args[0] ?? ''),) ?? ['dist',])
    .map(function folderGlob(folder,) {
      return `${inPackage(folder,)}/**`;
    },);
}

//endregion What a step writes

//region What a list holds and what a task runs

/**
 Paths that stand for what a written glob may name.

 @param written - glob of {@link writtenBy}

 @returns a file and a nested file of a folder, or the glob itself for a single file
 */
function probesOf(written: string,): readonly string[] {
  if (!written.endsWith('/**',)) return [written,];
  /**
   The folder.
   */
  const folder = written.slice(
    0,
    -'/**'.length,
  );
  return [
    `${folder}/probe.mjs`,
    `${folder}/nested/probe.mjs`,
  ];
}

/**
 Whether a `files` list holds anything a written glob names.

 @param list - `files` target

 @param written - glob of {@link writtenBy}

 @returns whether one of the list's globs takes it and none of its left-out globs does

 @example
 ```ts
 listHolds({ list, written: 'package/a/b/dist/final/node/**', },);
 ```
 */
export function listHolds({
  list,
  written,
}: {
  readonly list: PantsTarget;
  readonly written: string;
},): boolean {
  return probesOf(written,)
    .some(function isHeld(path,) {
    /**
     Whether one glob matches the path.

     @param glob - glob of the list

     @returns whether it does
     */
      function matches(glob: string,): boolean {
        return posix.matchesGlob(
          path,
          glob,
        );
      }
      return list.sources
        .some(matches,)
        && (!list.leftOut
          .some(matches,));
    },);
}

/**
 Every target a task runs: itself and everything its `execution_dependencies` reach.

 @param address - target to start from

 @param targets - every target

 @returns the targets, the started one first

 @throws Error when an address names no target

 @example
 ```ts
 runBy({ address: 'package/a/b:test.unit', targets, },);
 ```
 */
export function runBy({
  address,
  targets,
}: {
  readonly address: string;
  readonly targets: ReadonlyMap<string, PantsTarget>;
},): readonly PantsTarget[] {
  /**
   Addresses still to follow.
   */
  const pending = [address,];
  /**
   Targets reached.
   */
  const reached = new Map<string, PantsTarget>();
  // The loop reaches what it appends, so the list is its own queue.
  for (const next of pending) {
    if (reached.has(next,)) continue;
    /**
     The target it names.
     */
    const target = targets.get(next,);
    if (target === undefined) throw new Error(`no target ${next} in its BUILD file`,);
    reached.set(
      next,
      target,
    );
    pending.push(...target.dependencies,);
  }
  return [...reached.values(),];
}

//endregion What a list holds and what a task runs
