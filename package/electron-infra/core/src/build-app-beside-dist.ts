/**
 Builds an Electron app package without ever emptying a folder of its `dist/`.

 Every step writes into a folder of this run's own beside `dist/`. When all have succeeded, each file is renamed into
 `dist/`, and what the build did not make is removed from the folders the build owns. So a file both the last build and
 this one make is there at every instant, a build that fails leaves the last one as it was, and two builds of one
 checkout can run at once.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';

import { buildBesideAndMoveIn, } from '@monochromatic-dev/config-rolldown/build-beside-and-move-in.ts';

import { ELECTRON_BUILD_FOLDER_VARIABLE, } from './build-folder.ts';

/**
 One program the build runs, with its arguments.
 */
export type BuildStep = {
  readonly command: string;
  readonly args: readonly string[];
};

/**
 Thrown when a step of the build ends without success.
 */
export class BuildStepFailedError extends Error {
  /**
   Names the step and how it ended.

   @param step - step that ran

   @param ending - exit code, or the signal that ended it
   */
  public constructor({
    step,
    ending,
  }: {
    readonly step: BuildStep;
    readonly ending: unknown;
  },) {
    super(`${step.command} ${step.args
      .join(' ',)} ended with ${String(ending,)}`,);
    this.name = 'BuildStepFailedError';
  }
}

/**
 Run one step with its output shown, writing into the folder given.

 @param step - step

 @param folder - folder the step writes into

 @throws BuildStepFailedError when it ends without success
 */
async function runStep({
  step,
  folder,
}: {
  readonly step: BuildStep;
  readonly folder: string;
},): Promise<void> {
  /**
   The step's process.
   */
  const child = spawn(
    step.command,
    [...step.args,],
    {
      stdio: 'inherit',
      env: {
        ...process.env,
        [ELECTRON_BUILD_FOLDER_VARIABLE]: folder,
      },
    },
  );
  /**
   What the process's end reported: its exit code, then the signal that ended it.
   */
  const ending: readonly unknown[] = await once(
    child,
    'exit',
  );
  /**
   Its exit code, `null` when a signal ended it, and that signal.
   */
  const [code, signal,] = ending;
  if (code !== 0) throw new BuildStepFailedError({
    step,
    ending: code ?? signal,
  },);
}

/**
 Run an app package's build steps beside its `dist/`, then move the result in.

 @param ownedFolders - folders of `dist/` whose files the build replaces; anything else in `dist/` is left alone

 @param steps - the steps in order, given the folder they write into

 @throws Error when a step fails or writes nothing, leaving `dist/` as it was

 @example
 ```ts
 await buildAppBesideDist({
   ownedFolders: ['app', 'tools'],
   steps: (folder) => [{ command: 'tsrs', args: ['--project', 'tsconfig.build.json', '--outDir', join(folder, 'app')] }],
 });
 ```
 */
export async function buildAppBesideDist({
  ownedFolders,
  steps,
}: {
  readonly ownedFolders: readonly string[];
  readonly steps: (folder: string,) => readonly BuildStep[];
},): Promise<void> {
  /**
   First parts of the names the build replaces.
   */
  const owned: ReadonlySet<string> = new Set(ownedFolders,);
  await buildBesideAndMoveIn({
    finalFolder: 'dist',
    build: async function runEveryStep(folder: string,): Promise<void> {
      for (const step of steps(folder,)) {
        // oxlint-disable-next-line no-await-in-loop -- each step reads what the one before it wrote
        await runStep({
          step,
          folder,
        },);
      }
    },
    leftAlone: function isNotOwned(name: string,): boolean {
      /**
       Folder of `dist/` the name is in.
       */
      const [top = name,] = name.split('/',);
      return !owned.has(top,);
    },
  },);
}
