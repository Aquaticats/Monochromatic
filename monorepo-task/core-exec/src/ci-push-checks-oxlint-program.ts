/**
 The programs the Oxlint package check runs: Git and package task commands through Pants, and the package's own built
 wrapper.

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
  sayOnStandardError,
} from './github-actions-step-support.ts';
import { limitOfProgram, } from './limit-of-a-started-program.ts';
import {
  NOTHING_FOUND,
  present,
  type Absence,
} from './ci-push-checks-types.ts';
import {
  oxlintBuildNeeds,
  packageNeedsOwnBuild,
} from './ci-push-checks-oxlint-build-needs.ts';
import {
  PANTS_PROGRAM,
  pantsExportCodegenArgsOf,
} from './pants-task-invocation.ts';
import {
  declaresTarget,
  pathWithPackageBins,
} from './ci-push-checks-oxlint-program-helpers.ts';
import { targetsIn, } from './ci-push-checks-build-targets.ts';
import { oxlintTaskNamesOf, } from './ci-push-checks-task-programs.ts';

//region The task declarations and answer shapes

/**
 Pants target name a package's full build task carries.
 */
const BUILD_TARGET_NAME = 'build';

/**
 Pants target name a package's JavaScript-only build task carries.
 */
const JS_BUILD_TARGET_NAME = 'build.js';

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
   Why the program could not be started at all, when the package cannot be built on a CI runner.
   */
  readonly unavailable?: string;
  /**
   After how long the program was stopped, or left out for one that ended by itself.
   */
  readonly stoppedAfterMilliseconds?: number;
};

/**
 How long the linter may work on one package, so one that never ends costs its own package and not the job with the others'
 results: the linter of `package/oxlint-plugin/test-support` hung for 28 minutes in run 51832382215, until the job was
 cancelled. The slowest of the 225 packages of run 51808759454 took 56 s.
 */
const LINT_LIMIT_MILLISECONDS = 300_000;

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
  readonly paths?: readonly string[];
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
 Writes text to standard error as it is.

 @param text - the text

 @example
 ```ts
 toStandardError('a line\n');
 ```
 */
function toStandardError(text: string,): void {
  process.stderr
    .write(text,);
}

/**
 Runs one package's Oxlint wrapper with its output kept. What it writes to standard error is passed on in one piece at its
 end, so the texts of packages linted at the same time do not mix.

 @param folder - repository-relative package directory or the root's mark

 @param cwd - the checkout root

 @param limitMilliseconds - how long it may run

 @param paths - files of that folder to lint, empty to lint the whole folder

 @param passOnErrors - gets what the wrapper wrote to standard error, once, at its end

 @returns the wrapper's status and standard output

 @example
 ```ts
 await runOxlintTask({ folder: 'package/named-error/core', cwd: process.cwd() });
 ```
 */
export async function runOxlintTask({
  folder,
  cwd,
  limitMilliseconds = LINT_LIMIT_MILLISECONDS,
  paths = [],
  passOnErrors = toStandardError,
}: {
  readonly folder: string;
  readonly cwd: string;
  readonly limitMilliseconds?: number;
  readonly paths?: readonly string[];
  readonly passOnErrors?: (text: string,) => void;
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
   The child, whose standard output is captured for the summary. It leads a group of its own, so that what it starts can be
   stopped with it.
   */
  const child = spawn(
    process.execPath,
    [
      entry,
      ...paths,
    ],
    {
      cwd: packageFolder,
      detached: true,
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
        'pipe',
      ],
    },
  );
  /**
   Standard error collected as it arrives.
   */
  const errorPieces: string[] = [];
  child.stderr
    .setEncoding('utf8',)
    .on(
    'data',
    function collectError(chunk: string,) {
      errorPieces.push(chunk,);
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
   What ends the linter at its limit, cleared when the run is over.
   */
  using limit = limitOfProgram({
    child,
    limitMilliseconds,
    onHeldOutput: function leaveIt(): void {
      sayOnStandardError(`the linter of ${folder} has ended, but a process it started still holds its output; that process is left running`,);
    },
  },);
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
  /**
   All it wrote to standard error.
   */
  const errorText = errorPieces.join('',);
  // It ends with a line break, because GitHub reads an `::error::` line of the check only at the start of a line.
  if (errorText !== '') passOnErrors(errorText.endsWith('\n',) ? errorText : `${errorText}\n`,);
  return {
    status: (typeof code) === 'number' ? code : 1,
    stdout: pieces.join('',),
    ...(limit.passed() ? { stoppedAfterMilliseconds: limitMilliseconds, } : {}),
  };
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

 @example
 ```ts
 await buildTaskNameOf({ folder: 'package/a/b', cwd: process.cwd(), });
 ```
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
   The package's committed task definitions, empty when it has no `BUILD` file.
   */
  const text = await readTextIfPresent(join(
    cwd,
    folder,
    'BUILD',
  ),);
  /**
   Whether the package declares the JavaScript-only build task.
   */
  const hasJsBuild = declaresTarget({
    buildText: text,
    targetName: JS_BUILD_TARGET_NAME,
  },);
  /**
   Whether the package declares the full build task.
   */
  const hasFullBuild = declaresTarget({
    buildText: text,
    targetName: BUILD_TARGET_NAME,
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
 Runs one package's build task through the Pants the workflow's setup put on `PATH`.

 @param folder - repository-relative package directory

 @param cwd - the checkout root

 @param useFullBuild - whether the package's lint needs generated source, forcing the full build task when declared

 @returns the build's status and captured standard output, or an unavailable reason when the CI runner cannot start the build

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
   The generated Pants BUILD file `pantsExportCodegenArgsOf` resolves the target in.
   */
  const buildFile = await readTextIfPresent(join(
    cwd,
    folder,
    'BUILD',
  ),);
  if (buildFile === '') {
    return {
      status: 1,
      stdout: '',
      unavailable: 'it needs a build and has no Pants BUILD file',
    };
  }
  return await capturedProgram({
    file: PANTS_PROGRAM,
    args: pantsExportCodegenArgsOf({ task: `//${folder}:${taskName.value}`, },),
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
 Whether one `BUILD` file declares an Oxlint task, chosen by what its targets run.

 @param buildText - the file's text, empty for a package without one

 @returns whether it does

 @example
 ```ts
 declaresOxlintTask('run_shell_command(\n    name="lint.oxlint",\n    command="node oxlint-wrapper",\n)\n'); // true
 ```
 */
export function declaresOxlintTask(buildText: string,): boolean {
  return oxlintTaskNamesOf({ targets: targetsIn(buildText,), },)
    .length
    > 0;
}

/**
 Whether one package folder's committed `BUILD` file declares an Oxlint
 task.

 @param folder - repository-relative package directory

 @param cwd - the checkout root

 @returns whether the package has an Oxlint task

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
   The package's committed task definitions, empty when it has no `BUILD` file.
   */
  const text = await readTextIfPresent(join(
    cwd,
    folder,
    'BUILD',
  ),);
  return declaresOxlintTask(text,);
}

//endregion Running the programs
