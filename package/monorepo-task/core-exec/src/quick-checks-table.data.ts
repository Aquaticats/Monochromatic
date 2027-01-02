/**
 The table of quick checks the command before `main` runs, one row per check: its name, what in a change calls for it,
 and the command lines it runs as plain lists of words.

 @module
 */

import { CHECK_CATALOGUE, } from './ci-push-checks-catalogue.ts';
import { SHARED_INPUT_PATTERNS, } from './ci-push-checks-catalogue.data.ts';
import { pantsTaskInvocationOf, } from './pants-task-invocation.ts';
import { rustToolchainChannelFromLock, } from './rust-toolchain-file.ts';
import { NOT_JUDGED_STATUS, } from './quick-checks-running.ts';

//region What a row and a change are

/**
 One command line: the program found on `PATH` followed by its arguments.

 @example
 ```ts
 const command: Command = ['node', 'script.ts'];
 ```
 */
export type Command = readonly string[];

/**
 What one change holds, read through Git by the command and supplied by a test without one.

 @example
 ```ts
 const change: Change = { base: 'a', head: 'b', paths: ['x.ts'], textsAt };
 ```
 */
export type Change = {
  /**
   The commit the change starts after.
   */
  readonly base: string;
  /**
   The commit the change ends at.
   */
  readonly head: string;
  /**
   The repository-relative paths that differ between the base and the head.
   */
  readonly paths: readonly string[];
  /**
   Each named file's text at the base and at the head, in that order, or an empty string for one side that holds none.
   */
  readonly textsAt: (paths: readonly string[]) => Promise<ReadonlyMap<string, readonly string[]>>;
};

/**
 One quick check: its name, what in a change calls for it and the command lines it runs.

 @example
 ```ts
 const check: QuickCheck = { name: 'lint', calledBy: ['**\/*.md'], runs: [['node', 'lint.ts']] };
 ```
 */
export type QuickCheck = {
  /**
   Plain words naming the check in the report.
   */
  readonly name: string;
  /**
   The path patterns that call for the check, or a function of the change for a check that reads file text.
   */
  readonly calledBy: readonly string[] | ((change: Change) => Promise<boolean>);
  /**
   The command lines to run, or a function that builds them from the workflow test files Git lists.
   */
  readonly runs:
    | readonly Command[]
      | ((workflowTestFiles: () => Promise<readonly string[]>) => Promise<readonly Command[]>);
  /**
   The Pants target that is built before the check starts, for a check that reads what it writes. A build among `runs`
   would come too late: the `node` commands start at once, beside the Pants commands.
   */
  readonly buildsFirst?: string;
  /**
   The exit status a command ends with to say it could not judge the change and left the question to GitHub.
   */
  readonly notJudgedStatus?: number;
};

//endregion What a row and a change are

//region The patterns a catalogue check reads

/**
 The path patterns a push-checks catalogue check reads, with the shared inputs when it states none.

 @param id - the check id the quick-checks table names

 @returns the path patterns that call for the check

 @example
 ```ts
 catalogueReads('lint');
 ```
 */
function catalogueReads(id: string,): readonly string[] {
  /**
   The catalogue entry with this id, when one names it.
   */
  const found = CHECK_CATALOGUE.find(function hasId(check: { readonly id: string; },): boolean {
    return check.id === id;
  },);
  if (found === undefined) {
    throw new Error(`the quick checks name a push-checks check this repository does not have: ${id}`,);
  }
  return [
    ...found.reads,
    ...(found.sharedInputs ?? SHARED_INPUT_PATTERNS),
  ];
}

//endregion The patterns a catalogue check reads

//region Building the command words

/**
 The program that runs a script or a test discovery.
 */
const NODE = 'node';

/**
 The program that builds a package in its workspace checkout.
 */
const PANTS = 'pants';

/**
 The repository-relative program that starts named unit-test files with their package folder as the working folder.
 */
const DISCOVERY = 'package/monorepo-task/core-exec/src/root-unit-test-discovery.ts';

/**
 A command that runs one script with Node.

 @param script - the repository-relative script or test discovery program

 @returns the command words

 @example
 ```ts
 nodeCommand('package/a/script.ts');
 ```
 */
function nodeCommand(script: string,): Command {
  return [
    NODE,
    script,
  ];
}

/**
 A command that runs named unit-test files through the repository's test discovery.

 @param file - the repository-relative unit-test file

 @returns the command words

 @example
 ```ts
 unitTestCommand('package/a/x.unit.test.ts');
 ```
 */
function unitTestCommand(file: string,): Command {
  return [
    NODE,
    DISCOVERY,
    file,
  ];
}

//endregion Building the command words

//region The checks that look at a file's text

/**
 Whether a changed file's old or new text names podman or docker.

 @param change - what the change touches and holds

 @returns whether any changed file names one of the container programs

 @example
 ```ts
 await namesPodmanOrDocker(change);
 ```
 */
async function namesPodmanOrDocker(change: Change,): Promise<boolean> {
  /**
   Every changed file's text at the base and at the head.
   */
  const texts = await change.textsAt(change.paths,);
  for (const [before = '', after = '',] of texts.values()) {
    /**
     Both texts joined and lowercased, so a program name written in any case is found.
     */
    const lower = `${before}\n${after}`.toLowerCase();
    if (lower.includes('podman',) || lower.includes('docker',)) return true;
  }
  return false;
}

/**
 Whether the Rust version in `chromapm.lock.json` differs between the base and the head.

 A lock that cannot be read on either side counts as a changed Rust version, so the check that reads it runs and names
 what is wrong rather than being skipped quietly.

 @param change - what the change touches and holds

 @returns whether the Rust version changed

 @example
 ```ts
 await rustToolchainVersionChanged(change);
 ```
 */
async function rustToolchainVersionChanged(change: Change,): Promise<boolean> {
  /**
   The lock text at the base and at the head.
   */
  const [
    oldText = '',
    newText = '',
  ] = (await change.textsAt(['chromapm.lock.json',],)).get(
    'chromapm.lock.json',
  ) ?? [];
  if (oldText === newText) return false;
  try {
    return rustToolchainChannelFromLock(oldText,) !== rustToolchainChannelFromLock(newText,);
  }
  catch (error) {
    // A lock whose Rust row cannot be read is judged by the check that reads the lock, not skipped here.
    void String(error,);
    return true;
  }
}

/**
 The programs the tasks of a BUILD file ask for: what a task starts, and each program Pants looks for on the computer.

 @param text - the BUILD file's text, empty when there is none

 @returns the quoted names

 @example
 ```ts
 programsAskedFor('adhoc_tool(name="lint", runnable="//:oxlint")'); // ['runnable="//:oxlint"']
 ```
 */
function programsAskedFor(text: string,): readonly string[] {
  return [
    'runnable="',
    'binary_name="',
  ].flatMap(function namesAfter(words,): readonly string[] {
    return text.split(words,)
      .slice(1,)
      .map(function withTheName(rest,): string {
        return `${words}${rest.slice(
          0,
          rest.indexOf('"',),
        )}"`;
      },);
  },);
}

/**
 Whether a task asks for a program that its BUILD file did not ask for before.

 @param change - what the change touches and holds

 @returns whether any changed BUILD file names another program now

 @example
 ```ts
 await asksForAnotherProgram(change);
 ```
 */
async function asksForAnotherProgram(change: Change,): Promise<boolean> {
  /**
   Every changed BUILD file.
   */
  const buildFiles = change.paths
    .filter(function isBuildFile(path: string,): boolean {
      return (path === 'BUILD') || path.endsWith('/BUILD',);
    },);
  /**
   Each changed BUILD file's text at the base and at the head.
   */
  const texts = await change.textsAt(buildFiles,);
  return buildFiles.some(function namesAnother(path: string,): boolean {
    /**
     The file's text at the base and at the head.
     */
    const [
      before = '',
      after = '',
    ] = texts.get(path,) ?? [];
    /**
     The programs asked for before.
     */
    const known = new Set(programsAskedFor(before,),);
    return programsAskedFor(after,)
      .some(function isNew(program: string,): boolean {
        return !known.has(program,);
      },);
  },);
}

/**
 The command that runs every core-exec unit test naming the workflow or action folder that Git lists.

 @param workflowTestFiles - the Git listing of those test files

 @returns the command list, empty when Git lists none

 @example
 ```ts
 await workflowFolderTests(async function files() { return []; });
 ```
 */
async function workflowFolderTests(
  workflowTestFiles: () => Promise<readonly string[]>,
): Promise<readonly Command[]> {
  /**
   Every core-exec unit test that names the workflow or action folder.
   */
  const files = await workflowTestFiles();
  if (files.length === 0) return [];
  return [
    [
      NODE,
      DISCOVERY,
      ...files,
    ],
  ];
}

//endregion The checks that look at a file's text

//region The commands the two Pants checks and the sandbox manifest check run

/**
 Check `sandbox-deps.json` against the manifest built from `pnpm-lock.yaml`.
 */
const SANDBOX_DEPS_CHECK_COMMAND: Command = [
  NODE,
  'package/monorepo-task/pants-build/src/generate.ts',
  '--check',
];

/**
 Check `package/config/pnpr/config.yaml` against what its generator renders from the workspace packages.
 */
const PACKAGE_SERVER_CONFIG_CHECK_COMMAND: Command = [
  NODE,
  '--disable-warning=ExperimentalWarning',
  'package/config/pnpr/src/generate-config.ts',
  '--check',
];

/**
 Builds what the unit tests of `core-exec` read.
 */
const CORE_EXEC_BUILD_TARGET = '//package/monorepo-task/core-exec:build';

/**
 Builds what the unit tests of the recipe package read.
 */
const DEV_TOOLS_RECIPE_BUILD_TARGET = '//package/mvm/dev-tools-recipe:build.js.node';

/**
 The sandboxed fuzz task that loads `package/test-harness/core` sources.
 */
const SANDBOXED_FUZZ_COMMAND: Command = [
  PANTS,
  '--no-pantsd',
  'export-codegen',
  '//package/toml-edit/core.fuzz:test.scope',
];

/**
 The sandboxed extension task that loads `package/test-harness/core` sources.
 */
const SANDBOXED_EXTENSION_COMMAND: Command = [
  PANTS,
  '--no-pantsd',
  'export-codegen',
  '//package/pi-plugin/openai-fast:verify.extension',
];

//endregion The commands the two Pants checks and the sandbox manifest check run

//region The root lint tasks of GitHub's quick job

/**
 What the address of a lint task in the repository's root `BUILD` file begins with.
 */
const ROOT_LINT_TASK = '//:lint.';

/**
 The quick checks that are one lint task of the repository's root, taken from the catalogue GitHub chooses from, so that a
 check added there runs before a landing as well. A task that reads every file stays with GitHub.
 */
const ROOT_LINT_CHECKS: readonly QuickCheck[] = CHECK_CATALOGUE.flatMap(function rowOf({
  id,
  job,
  task,
  title,
  wholeTree,
},): readonly QuickCheck[] {
  if ((job !== 'quick') || wholeTree) return [];
  if (!(task?.startsWith(ROOT_LINT_TASK,) ?? false)) return [];
  /**
   The words that start the task, by the kind of its target.
   */
  const { args, } = pantsTaskInvocationOf({ words: [task ?? '',], },);
  return [{
    name: title,
    calledBy: catalogueReads(id,),
    runs: [[
      PANTS,
      ...args,
    ],],
  },];
},);

//endregion The root lint tasks of GitHub's quick job

//region Every quick check

/**
 Every quick check, in the order the command reports them.

 @example
 ```ts
 QUICK_CHECKS.filter((check) => check.name.includes('lint'));
 ```
 */
export const QUICK_CHECKS: readonly QuickCheck[] = [
  ...ROOT_LINT_CHECKS,
  {
    // On 2027-01-02 three landings moved files of the Git program into packages of their own and main was red four times
    // because tests, tables and BUILD files still named the moved files at their old place.
    name: 'no code, configuration or BUILD file still names a moved or deleted file at its old place',
    calledBy: ['**',],
    runs: [nodeCommand('package/monorepo-task/core-exec/src/quick-checks-a-moved-file-is-named-nowhere-at-its-old-place.ts',),],
  },
  {
    name: 'the Cargo lock files the branch changed hold no release younger than the minimum age',
    calledBy: ['**/Cargo.lock',],
    runs: [nodeCommand('package/monorepo-task/core-exec/src/quick-checks-cargo-lock-age.ts',),],
  },
  {
    name: 'the Cargo lock files depending on a changed crate are current',
    calledBy: [
      '**/Cargo.toml',
      '**/Cargo.lock',
    ],
    runs: [nodeCommand('package/monorepo-task/core-exec/src/quick-checks-cargo-locks-current.ts',),],
  },
  {
    name: 'the repository linter over the changed static files and the workflow security check',
    calledBy: catalogueReads('lint',),
    runs: [nodeCommand('package/monorepo-task/core-exec/src/ci-push-checks-lint-changed.ts',),],
  },
  {
    name: 'the Oxlint package check over the changed TypeScript files',
    calledBy: [
      '**/*.ts',
      '**/*.tsx',
      '**/*.mts',
      '**/*.cts',
    ],
    runs: [nodeCommand('package/monorepo-task/core-exec/src/quick-checks-oxlint-changed.ts',),],
    notJudgedStatus: NOT_JUDGED_STATUS,
  },
  {
    name: 'the tests every package needs, the test tasks a job runs, foreign reads and Pants reading BUILD files',
    calledBy: catalogueReads('package-test-kinds',),
    runs: [nodeCommand('package/monorepo-task/core-exec/src/package-test-kinds.ts',),],
  },
  {
    name: 'every committed plugin bundle against the source it was built from',
    calledBy: catalogueReads('plugin-bundles',),
    runs: [nodeCommand('package/monorepo-task/core-exec/src/ci-push-checks-plugin-bundles-changed.ts',),],
  },
  {
    name: 'the claims repository Markdown makes about the current tree',
    calledBy: ['**/*.md',],
    runs: [unitTestCommand('package/monorepo-task/core-exec/src/repository-document-claims.unit.test.ts',),],
  },
  {
    name: 'every unit test file of an empty-home package loads the test harness first',
    calledBy: [
      'package/**/package.json',
      'package/**/*.unit.test.ts',
    ],
    runs: [nodeCommand('package/monorepo-task/core-exec/src/unit-test-files-load-the-harness-first.ts',),],
  },
  {
    name: 'every Rust test binary of an empty-home package takes the empty home in',
    calledBy: [
      'package/**/Cargo.toml',
      'package/**/*.rs',
    ],
    runs: [nodeCommand('package/monorepo-task/core-exec/src/rust-test-files-take-the-empty-home.ts',),],
  },
  {
    name: 'every core-exec unit test that names the workflow or action folder',
    calledBy: [
      '.github/workflows/',
      '.github/actions/',
    ],
    runs: workflowFolderTests,
    buildsFirst: CORE_EXEC_BUILD_TARGET,
  },
  {
    name: 'the Dylint toolchain file against the Rust version in chromapm.lock.json',
    calledBy: rustToolchainVersionChanged,
    runs: [unitTestCommand('package/monorepo-task/core-exec/src/rust-toolchain-file.unit.test.ts',),],
    buildsFirst: CORE_EXEC_BUILD_TARGET,
  },
  {
    name: 'the ledger of tracked files that name podman or docker and the limits of every container start',
    calledBy: namesPodmanOrDocker,
    runs: [unitTestCommand('package/container-limit/core/src/container-start-sites.unit.test.ts',),],
  },
  {
    name: 'the site-publish sparse checkouts against every workspace package the site reaches',
    calledBy: [
      'package/ssg/aquati.cat/',
      '**/package.json',
      'pnpm-workspace.yaml',
      '.github/workflows/site-publish.yml',
    ],
    runs: [unitTestCommand('package/ssg/aquati.cat/publish/site-publish-sparse-checkout.unit.test.ts',),],
  },
  {
    name: 'sandbox-deps.json against the manifest built from pnpm-lock.yaml',
    calledBy: [
      'pnpm-lock.yaml',
      'sandbox-deps.json',
      'package/monorepo-task/pants-build/src/',
    ],
    runs: [SANDBOX_DEPS_CHECK_COMMAND,],
  },
  {
    // On 2027-01-02 a new package landed with the version of a library the catalogue had moved on from that night.
    name: 'the committed files that file-enforcer writes against what it writes today',
    // GitHub asks at every push. Here it is asked for the files it reads and writes, as its configuration names them.
    calledBy: [
      'file-enforcer.config.jsonc',
      '.config/file-enforcer/',
      'rust-catalog.toml',
      '**/Cargo.toml',
      '**/package.json',
      'AGENTS.md',
      'CLAUDE.md',
      'LICENSE',
      'LICENSES/',
      '.agents/skills/',
      '.claude/skills/',
      '.claude/settings.json',
      '.factory/skills/',
      '.browserslistrc',
      'browserslist-data.lock.json',
    ],
    runs: [[
      PANTS,
      '--no-pantsd',
      'export-codegen',
      '//:check.files',
    ],],
  },
  {
    name: 'the package server configuration against what its generator renders from the workspace',
    calledBy: catalogueReads('pnpr-config-drift',),
    runs: [PACKAGE_SERVER_CONFIG_CHECK_COMMAND,],
  },
  {
    // A change of 256 lint tasks landed on 2027-01-01 with a program no rented machine was known to have.
    name: 'every program a task asks for is known to be on a rented machine',
    calledBy: asksForAnotherProgram,
    runs: [unitTestCommand('package/mvm/dev-tools-recipe/src/dev-tools-recipe-check-programs.unit.test.ts',),],
    buildsFirst: DEV_TOOLS_RECIPE_BUILD_TARGET,
  },
  {
    name: 'the source folders of each TypeScript package, which use each other in no new loop',
    calledBy: ['package/**/src/**/*.ts',],
    runs: [unitTestCommand('package/monorepo-task/core-exec/src/source-folders-of-a-package-use-each-other-in-no-new-loop.unit.test.ts',),],
    buildsFirst: CORE_EXEC_BUILD_TARGET,
  },
  {
    name: 'the folders a build makes against what Pants leaves out',
    calledBy: [
      'pants.toml',
      'package/config/rolldown/src/',
    ],
    runs: [
      unitTestCommand('package/monorepo-task/pants-build/src/pants-hears-nothing-of-a-folder-a-build-makes.unit.test.ts',),
      unitTestCommand('package/monorepo-task/pants-build/src/pants-takes-no-file-that-a-build-writes.unit.test.ts',),
    ],
  },
  {
    name: 'every program a BUILD file starts in another package',
    calledBy: [
      'BUILD',
      '**/BUILD',
      'package/monorepo-task/core-exec/src/',
    ],
    runs: [unitTestCommand('package/monorepo-task/pants-build/src/a-program-a-build-file-starts-in-another-package-is-there.unit.test.ts',),],
  },
  {
    name: 'the sandboxed tasks that load package/test-harness/core sources',
    calledBy: [
      'package/toml-edit/core.fuzz/',
      'package/pi-plugin/openai-fast/',
      'package/test-harness/core/',
    ],
    runs: [
      SANDBOXED_FUZZ_COMMAND,
      SANDBOXED_EXTENSION_COMMAND,
    ],
  },
];

//endregion Every quick check
