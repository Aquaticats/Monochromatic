/**
 The programs the Oxlint package check runs: Git and package task commands through the workflow's `task-run`, and the
 package's own built wrapper.

 This module holds the answer shape and the real runners; `ci-push-checks-oxlint-packages.ts` decides which packages run
 and judges their answers.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import {
  delimiter,
  join,
  relative,
  sep,
} from 'node:path';

import {
  readTextIfPresent,
  runProgram,
} from './github-actions-step-support.ts';
import {
  NOTHING_FOUND,
  present,
  type Absence,
} from './ci-push-checks-types.ts';
import {
  oxlintBuildNeeds,
  packageNeedsOwnBuild,
} from './ci-push-checks-oxlint-build-needs.ts';

//region The task declarations and answer shapes

/**
 The task declaration lines a package's `mise.toml` carries when it has the Oxlint task.
 */
const OXLINT_TASK_HEADINGS: ReadonlySet<string> = new Set([
  '[tasks."lint:oxlint"]',
  '[tasks.lint:oxlint]',
],);

/**
 The task declaration lines a package's `mise.toml` carries when it has a build task, which a fresh checkout needs
 before its tests can import the built output.
 */
const BUILD_TASK_HEADINGS: ReadonlySet<string> = new Set([
  '[tasks.build]',
  '[tasks."build"]',
],);

/**
 The task declaration lines a package's `mise.toml` carries when its JavaScript build task fans out the outputs its
 tests import, without also building unrelated native artifacts.
 */
const JS_BUILD_TASK_HEADINGS: ReadonlySet<string> = new Set([
  '[tasks."build:js"]',
  '[tasks.build:js]',
],);

/**
 What one program the check runs answered.
 */
export type OxlintProgramAnswer = {
  /**
   The exit status the program ended with.
   */
  readonly status: number;
  /**
   Standard output the program wrote.
   */
  readonly stdout: string;
  /**
   Why the program could not be started at all, when the package cannot be built on a mise-free runner.
   */
  readonly unavailable?: string;
};

/**
 Runs one program for the check.

 Injection is how the tests reach the check without Git or a task runner: a stand-in answers instead.
 */
export type OxlintProgramRunner = (request: {
  readonly file: string;
  readonly args: readonly string[];
  readonly cwd: string;
}) => Promise<OxlintProgramAnswer>;

/**
 Runs one package's task for the check.

 @param request - the package folder and the checkout

 @returns the task's status and captured standard output
 */
export type OxlintTaskRunner = (request: {
  readonly folder: string;
  readonly cwd: string;
  readonly useFullBuild?: boolean;
}) => Promise<OxlintProgramAnswer>;

/**
 Whether one package folder declares a task the check looks up.

 @param request - the package folder and the checkout

 @returns whether the package has the task
 */
export type OxlintTaskLookup = (request: {
  readonly folder: string;
  readonly cwd: string;
}) => Promise<boolean>;

//endregion The task declarations and answer shapes

//region Running the programs

/**
 Runs one program with its standard output kept.

 @param file - the program to start

 @param args - its arguments

 @param cwd - its working directory

 @returns its status and standard output

 @example
 ```ts
 await capturedProgram({ file: 'git', args: ['ls-files'], cwd });
 ```
 */
export async function capturedProgram({
  file,
  args,
  cwd,
}: {
  readonly file: string;
  readonly args: readonly string[];
  readonly cwd: string;
},): Promise<OxlintProgramAnswer> {
  /**
   What the program left.
   */
  const outcome = await runProgram({
    file,
    args,
    cwd,
    captureStdout: true,
  },);
  return {
    status: outcome.status,
    stdout: outcome.stdout,
  };
}

/**
 Runs one package's `lint:oxlint` wrapper with its standard error passing through and its output kept.

 @param folder - repository-relative package directory

 @param cwd - the checkout root

 @returns the wrapper's status and standard output

 @example
 ```ts
 await runOxlintTask({ folder: 'package/named-error/core', cwd: process.cwd() });
 ```
 */
export async function runOxlintTask({
  folder,
  cwd,
}: {
  readonly folder: string;
  readonly cwd: string;
}): Promise<OxlintProgramAnswer> {
  /**
   The package folder the wrapper's working directory is.
   */
  const packageFolder = join(
    cwd,
    folder,
  );
  /**
   The built wrapper when this checkout has it, otherwise the TypeScript source the runner's Node strips.
   */
  const built = join(
    cwd,
    'package',
    'monorepo-task',
    'core-exec',
    'dist',
    'final',
    'node',
    'oxlint-wrapper.mjs',
  );
  /**
   The TypeScript source wrapper used when no built wrapper exists.
   */
  const source = join(
    cwd,
    'package',
    'monorepo-task',
    'core-exec',
    'src',
    'oxlint-wrapper.ts',
  );
  /**
   Whether the built wrapper exists and holds content.
   */
  const builtExists = (await readTextIfPresent(built,)) !== '';
  /**
   The wrapper entry this checkout runs.
   */
  const entry = builtExists ? built : source;
  /**
   The child, whose standard error passes through and whose standard output is captured for the summary.
   */
  const child = spawn(
    process.execPath,
    [entry,],
    {
      cwd: packageFolder,
      env: {
        ...process.env,
        PATH: pathWithPackageBins({
          root: cwd,
          cwd: packageFolder,
        },),
      },
      stdio: [
        'ignore',
        'pipe',
        'inherit',
      ],
    },
  );
  /**
   Standard output collected as it arrives.
   */
  const pieces: string[] = [];
  child.stdout
    .setEncoding('utf8',)
    .on(
    'data',
    function collect(chunk: string,) {
      pieces.push(chunk,);
    },
    );
  /**
   How the child ended.
   */
  const ended: readonly unknown[] = await once(
    child,
    'close',
  );
  /**
   The child's exit status, which a signal replaces with 1.
   */
  const [code,] = ended;
  return {
    status: (typeof code) === 'number' ? code : 1,
    stdout: pieces.join('',),
  };
}

/**
 The `PATH` one package's tools are found through: every `node_modules/.bin` from the package folder up to the root,
 then the inherited `PATH`.

 @param root - the checkout root

 @param cwd - the package folder

 @returns the `PATH` value

 @example
 ```ts
 pathWithPackageBins({ root: '/repo', cwd: '/repo/package/a/b' });
 ```
 */
function pathWithPackageBins({
  root,
  cwd,
}: {
  readonly root: string;
  readonly cwd: string;
}): string {
  /**
   The path segments from the checkout root to the package folder.
   */
  const relativeParts = relative(
    root,
    cwd,
  )
    .split(sep,)
    .filter(function nonEmpty(part: string,): boolean {
      return part !== '';
    },);
  /**
   The package bin folders from deepest to the one under the checkout root.
   */
  const directories = relativeParts
    .map(function binFolderAtPart(
      _part: string,
      index: number,
    ): string {
      return join(
        root,
        ...relativeParts.slice(
          0,
          index + 1,
        ),
        'node_modules',
        '.bin',
      );
    },)
    .toReversed();
  /**
   The environment holding the inherited PATH.
   */
  const {
    PATH,
  } = process.env;
  /**
   The inherited PATH value, empty when it is unset.
   */
  const inheritedPath = PATH
    ?? '';
  directories.push(
    join(
      root,
      'node_modules',
      '.bin',
    ),
    inheritedPath,
  );
  return directories.join(delimiter,);
}

/**
 The build task one package needs before its lint can read its built output, or nothing when its Oxlint check needs
 no own build.

 A package that declares `build:js` runs that JavaScript-only fanout so unrelated native builds are not started in the
 quick job; another package runs its `build` task, unless it declares a `Cargo.toml` and no JavaScript build task. A
 package whose lint imports a generated source module the checkout does not hold runs its full `build` task, because
 that task runs the generating steps before the bundle.

 @param folder - repository-relative package directory

 @param cwd - the checkout root

 @param useFullBuild - whether the package's lint needs generated source, which forces the full build task when declared

 @returns the task name, or nothing
 */
export async function buildTaskNameOf({
  folder,
  cwd,
  useFullBuild,
}: {
  readonly folder: string;
  readonly cwd: string;
  readonly useFullBuild?: boolean;
},): Promise<Absence<string>> {
  /**
   The package's task declarations, empty when it has no `mise.toml`.
   */
  const text = await readTextIfPresent(join(
    cwd,
    folder,
    'mise.toml',
  ),);
  /**
   The trimmed declaration headings the package declares.
   */
  const headings = text.split('\n',)
    .map(function trimmedLine(rawLine: string,): string {
      return rawLine.trim();
    },);
  /**
   Whether the package declares the JavaScript-only build task.
   */
  const hasJsBuild = headings.some(function isJsBuild(line: string,): boolean {
    return JS_BUILD_TASK_HEADINGS.has(line,);
  },);
  /**
   Whether the package declares the full build task.
   */
  const hasFullBuild = headings.some(function isBuild(line: string,): boolean {
    return BUILD_TASK_HEADINGS.has(line,);
  },);
  if ((!hasJsBuild) && (!hasFullBuild)) return NOTHING_FOUND;
  /**
   Whether the lint needs a generated source module before the bundle can run.
   */
  const needsGeneratedSource = useFullBuild
    ?? (await oxlintBuildNeeds({
      folder,
      cwd,
    },)).generatedSource;
  if (needsGeneratedSource && hasFullBuild) return present('build',);
  if (hasJsBuild) return present('build:js',);
  /**
   The package's Cargo manifest, empty when it has none.
   */
  const cargo = await readTextIfPresent(join(
    cwd,
    folder,
    'Cargo.toml',
  ),);
  if (cargo !== '') return NOTHING_FOUND;
  return present('build',);
}

/**
 Whether the package's `task.ts` declares one task name, which the mise-free `task-run` loads its tasks from.

 @param folder - repository-relative package directory

 @param cwd - the checkout root

 @param taskName - the task the check wants to run

 @returns why the task cannot run there, or nothing when it is declared
 */
async function missingTaskFileReasonOf({
  folder,
  cwd,
  taskName,
}: {
  readonly folder: string;
  readonly cwd: string;
  readonly taskName: string;
},): Promise<string | undefined> {
  /**
   The package's CI task file, empty when it is missing.
   */
  const text = await readTextIfPresent(join(
    cwd,
    folder,
    'task.ts',
  ),);
  if (text === '') {
    return `it needs a build and has no task.ts, which CI's mise-free task-run loads tasks from`;
  }
  /**
   The quoted spellings a task key can take in the task file.
   */
  const quoted = [
    `'${taskName}'`,
    `"${taskName}"`,
    `\`${taskName}\``,
  ];
  if (!quoted.some(function isDeclared(spelling: string,): boolean {
    return text.includes(spelling,);
  },)) {
    return `it needs a build and its task.ts declares no ${taskName} task for CI's mise-free task-run`;
  }
  return undefined;
}

/**
 Runs one package's build task through the `task-run` the workflow's setup put on `PATH`.

 @param folder - repository-relative package directory

 @param cwd - the checkout root

 @param useFullBuild - whether the package's lint needs generated source, forcing the full build task when declared

 @returns the build's status and captured standard output, or an unavailable reason when no mise-free task can run

 @example
 ```ts
 await runBuildTask({ folder: 'package/named-error/core', cwd: process.cwd() });
 ```
 */
export async function runBuildTask({
  folder,
  cwd,
  useFullBuild,
}: {
  readonly folder: string;
  readonly cwd: string;
  readonly useFullBuild?: boolean;
},): Promise<OxlintProgramAnswer> {
  /**
   The build task this package needs, or nothing when it needs none.
   */
  const taskName = await buildTaskNameOf({
    folder,
    cwd,
    ...(useFullBuild === undefined ? {} : { useFullBuild, }),
  },);
  if (!taskName.present) {
    return {
      status: 1,
      stdout: '',
      unavailable: 'it needs a build and declares no build or build:js task to run on this machine',
    };
  }
  /**
   Why the task cannot run through CI's mise-free task-run, if it cannot.
   */
  const missingReason = await missingTaskFileReasonOf({
    folder,
    cwd,
    taskName: taskName.value,
  },);
  if (missingReason !== undefined) {
    return {
      status: 1,
      stdout: '',
      unavailable: missingReason,
    };
  }
  return await capturedProgram({
    file: 'task-run',
    args: [`//${folder}:${taskName.value}`,],
    cwd,
  },);
}

/**
 Whether one package's lint needs its own build output or generated source before its Oxlint run.

 @param folder - repository-relative package directory

 @param cwd - the checkout root

 @returns whether the package needs its own build

 @example
 ```ts
 await hasBuildTask({ folder: 'package/named-error/core', cwd: process.cwd() });
 ```
 */
export async function hasBuildTask({
  folder,
  cwd,
}: {
  readonly folder: string;
  readonly cwd: string;
},): Promise<boolean> {
  return await packageNeedsOwnBuild({
    folder,
    cwd,
  },);
}

/**
 The workspace package folders whose built output one package's linted imports read.

 @param folder - repository-relative package directory

 @param cwd - the checkout root

 @returns the dependency folders, ordered

 @example
 ```ts
 await buildDependencyFolders({ folder: 'package/kwin/key-helper', cwd: process.cwd() });
 ```
 */
export async function buildDependencyFolders({
  folder,
  cwd,
}: {
  readonly folder: string;
  readonly cwd: string;
},): Promise<readonly string[]> {
  return (await oxlintBuildNeeds({
    folder,
    cwd,
  },)).dependencyFolders;
}

/**
 Whether one package folder's `mise.toml` declares the Oxlint task.

 @param folder - repository-relative package directory

 @param cwd - the checkout root

 @returns whether the package has `lint:oxlint`

 @example
 ```ts
 await hasOxlintTask({ folder: 'package/named-error/core', cwd: process.cwd() });
 ```
 */
export async function hasOxlintTask({
  folder,
  cwd,
}: {
  readonly folder: string;
  readonly cwd: string;
},): Promise<boolean> {
  /**
   The package's task declarations, empty when it has no `mise.toml`.
   */
  const text = await readTextIfPresent(join(
    cwd,
    folder,
    'mise.toml',
  ),);
  for (const rawLine of text.split('\n',)) {
    if (OXLINT_TASK_HEADINGS.has(rawLine.trim(),)) return true;
  }
  return false;
}

//endregion Running the programs
