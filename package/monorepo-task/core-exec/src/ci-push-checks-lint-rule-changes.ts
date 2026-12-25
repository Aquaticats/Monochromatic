/**
 The changes of a commit range that alter what the lint check reports on files the range did not change.

 A push run lints only the static files its range changed, so a rule that started to apply to an unchanged file was
 reported by the daily run alone. A range holding one of these changes is linted as the whole tree instead:

 - a linter configuration, `monochromatic-lint.config.jsonc` in any folder, which decides the rules of the files under it;
 - a file a linter configuration gives an option, such as a layout rule's allow list;
 - the lint check's own programs, `ci-push-checks-lint-*.ts`, which decide what is read and which findings fail;
 - the linter's row of `chromapm.lock.json`, which is the release the quick job installs. Other rows of the lock change far
   more often and start nothing.

 The linter's sources are not in this list: the check runs the release the lock names, so a change to the sources reaches
 the check with the lock's row.

 The linter cannot say which rules a new release or configuration changes, so there is no narrower list of files to read
 than all of them.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's Node.

 @module
 */

import {
  listedPathsOf,
  LintSelectionError,
  type GitRunner,
} from './ci-push-checks-lint-selection.ts';
import {
  jsonAt,
  rawJsonTextOrEmpty,
  say,
} from './github-actions-step-support.ts';
import { rowText, } from './repo-tools-setup-lock-rows.ts';

//region The files that decide what the linter reports

/**
 The name of a linter configuration, which the linter looks for in every folder above a file.
 */
const CONFIGURATION_NAME = 'monochromatic-lint.config.jsonc';

/**
 What the paths of the lint check's own programs start with.
 */
const CHECK_PROGRAMS_PREFIX = 'package/monorepo-task/core-exec/src/ci-push-checks-lint-';

/**
 What the path of a test file ends with: a test of the check changes nothing the check reports.
 */
const TEST_SUFFIX = '.unit.test.ts';

/**
 The lock the quick job installs its tools from.
 */
const LOCK_PATH = 'chromapm.lock.json';

/**
 The linter's row of the lock.
 */
const LINTER_ROW = 'cargo:monochromatic-lint';

//endregion The files that decide what the linter reports

//region Reading through Git

/**
 What one Git command printed.

 @param args - the arguments, whose first word names the Git verb a failure reports

 @param cwd - the checkout

 @param run - what runs `git`

 @returns its standard output

 @throws {@link LintSelectionError} When Git does not answer, because a range that was not read proves nothing

 @example
 ```ts
 const text = await printedBy({ args: ['show', 'HEAD:a.txt'], cwd, run });
 ```
 */
async function printedBy({
  args,
  cwd,
  run,
}: {
  readonly args: readonly string[];
  readonly cwd: string;
  readonly run: GitRunner;
},): Promise<string> {
  /**
   What Git answered.
   */
  const answer = await run({
    file: 'git',
    args,
    cwd,
  },);
  if (answer.status !== 0) {
    throw new LintSelectionError(
      `git ${args[0] ?? ''} ended with status ${String(answer.status,)}, so what the range changed about the linter is not known`,
    );
  }
  return answer.stdout;
}

/**
 One linter configuration as the head commit holds it.
 */
type Configuration = {
  /**
   The folder the configuration stands in, ending with a slash, or the empty string at the root: the paths it names are
   relative to it.
   */
  readonly folder: string;
  /**
   The configuration's text.
   */
  readonly text: string;
};

/**
 Every linter configuration of the head commit.

 @param cwd - the checkout

 @param run - what runs `git`

 @returns each configuration's folder and text

 @example
 ```ts
 const configurations = await configurationsOf({ cwd, run });
 ```
 */
async function configurationsOf({
  cwd,
  run,
}: {
  readonly cwd: string;
  readonly run: GitRunner;
},): Promise<readonly Configuration[]> {
  /**
   The configurations Git tracks, at any depth.
   */
  const paths = listedPathsOf({
    text: await printedBy({
      args: [
        'ls-files',
        '-z',
        '--',
        `:(glob)**/${CONFIGURATION_NAME}`,
      ],
      cwd,
      run,
    },),
  },)
    .filter(function isConfiguration(path: string,): boolean {
      return isConfigurationPath({ path, },);
    },);
  return await Promise.all(paths.map(async function read(path: string,): Promise<Configuration> {
    return {
      folder: path.slice(
        0,
        path.length - CONFIGURATION_NAME.length,
      ),
      text: await printedBy({
        args: [
          'show',
          `HEAD:${path}`,
        ],
        cwd,
        run,
      },),
    };
  },),);
}

//endregion Reading through Git

//region Telling which changes matter

/**
 Whether a path is a linter configuration.

 @param path - the repository-relative path

 @returns whether the file's name is the configuration's

 @example
 ```ts
 isConfigurationPath({ path: '.github/workflows/monochromatic-lint.config.jsonc' }); // true
 ```
 */
function isConfigurationPath({ path, }: { readonly path: string; },): boolean {
  return (path === CONFIGURATION_NAME) || path.endsWith(`/${CONFIGURATION_NAME}`,);
}

/**
 Whether a configuration gives a path as the value of an option.

 A rule's option stands after a colon. A path listed under `files` or `ignores` stands after a bracket or a comma: it is a
 file the linter lints, which a change to it already starts.

 @param configuration - the configuration

 @param path - the repository-relative path that changed

 @returns whether an option's value is this path, written from the configuration's folder

 @example
 ```ts
 isNamedByOption({ configuration: { folder: '', text: '{"allow": "a/list.txt"}' }, path: 'a/list.txt' }); // true
 ```
 */
function isNamedByOption({
  configuration,
  path,
}: {
  readonly configuration: Configuration;
  readonly path: string;
},): boolean {
  /**
   The configuration's folder and text.
   */
  const {
    folder,
    text,
  } = configuration;
  if (!path.startsWith(folder,)) return false;
  /**
   The path as the configuration would write it: a JSON string, relative to its folder.
   */
  const written = JSON.stringify(path.slice(folder.length,),);
  /**
   The text before each place the path is written, and after the last.
   */
  const around = text.split(written,);
  return around.slice(
    0,
    -1,
  )
    .some(function endsWithColon(before: string,): boolean {
      return before.trimEnd()
        .endsWith(':',);
    },);
}

/**
 What tells the linter's row of one commit's lock apart from another's.

 @param commit - the commit whose lock is read

 @param cwd - the checkout

 @param run - what runs `git`

 @returns the row as text and the version it names

 @throws {@link LintSelectionError} When Git cannot print the lock of this commit

 @throws SyntaxError When the lock is not JSON

 @example
 ```ts
 const row = await linterRowOf({ commit: 'HEAD', cwd, run });
 ```
 */
async function linterRowOf({
  commit,
  cwd,
  run,
}: {
  readonly commit: string;
  readonly cwd: string;
  readonly run: GitRunner;
},): Promise<{
  readonly text: string;
  readonly version: string;
}> {
  /**
   The lock as that commit holds it. The quick job's clone holds no file of an older commit, so Git fetches this one on
   demand.
   */
  const lock = JSON.parse(await printedBy({
    args: [
      'show',
      `${commit}:${LOCK_PATH}`,
    ],
    cwd,
    run,
  },),) as unknown;
  /**
   The release the row names, which an older lock may not have.
   */
  const version = rowText({
    row: LINTER_ROW,
    lock,
    keys: ['version',],
  },);
  return {
    text: rawJsonTextOrEmpty(jsonAt({
      value: lock,
      keys: [
        'tools',
        LINTER_ROW,
      ],
    },),),
    version: version === '' ? 'none' : version,
  };
}

/**
 How the range changes the linter's row of the lock.

 @param since - the commit the range starts at

 @param cwd - the checkout

 @param run - what runs `git`

 @returns the change in words, alone in a list, or an empty list when the row is the same. A lock that cannot be read
   counts as a change, so that a release is never missed.

 @example
 ```ts
 await lockChangesOf({ since, cwd, run }); // ['chromapm.lock.json (cargo:monochromatic-lint 1 to 2)']
 ```
 */
async function lockChangesOf({
  since,
  cwd,
  run,
}: {
  readonly since: string;
  readonly cwd: string;
  readonly run: GitRunner;
},): Promise<readonly string[]> {
  try {
    /**
     The row at both ends of the range.
     */
    const [before, after,] = await Promise.all([
      linterRowOf({
        commit: since,
        cwd,
        run,
      },),
      linterRowOf({
        commit: 'HEAD',
        cwd,
        run,
      },),
    ],);
    if (before.text === after.text) return [];
    /**
     The releases in words. A row can change and keep its release, as when a platform's archive is added.
     */
    const releases = before.version === after.version
      ? `${after.version}, its row changed`
      : `${before.version} to ${after.version}`;
    return [`${LOCK_PATH} (${LINTER_ROW} ${releases})`,];
  }
  catch (error) {
    say(`The linter's row of ${LOCK_PATH} could not be compared: ${String(error,)}`,);
    return [`${LOCK_PATH} (its linter row could not be compared)`,];
  }
}

/**
 The changes of a range that alter what the linter reports on files the range did not change.

 @param since - the commit the range starts at

 @param cwd - the checkout

 @param run - what runs `git`

 @returns each changed path that matters, and the change of the linter's row, in words; empty for an ordinary range

 @throws {@link LintSelectionError} When Git cannot say what the range changed, because a lint that read nothing is not a lint

 @example
 ```ts
 const changes = await ruleChangesOf({ since, cwd, run });
 ```
 */
export async function ruleChangesOf({
  since,
  cwd,
  run,
}: {
  readonly since: string;
  readonly cwd: string;
  readonly run: GitRunner;
},): Promise<readonly string[]> {
  /**
   Every path the range added, changed or removed: a removed configuration changes rules as much as an edited one.
   */
  const changed = listedPathsOf({
    text: await printedBy({
      args: [
        'diff',
        '--name-only',
        '--no-renames',
        '-z',
        since,
        'HEAD',
      ],
      cwd,
      run,
    },),
  },);
  if (changed.length === 0) return [];
  /**
   The configurations whose options may name a changed file.
   */
  const configurations = await configurationsOf({
    cwd,
    run,
  },);
  /**
   The changed paths that are rules by their own name, or that a configuration gives an option.
   */
  const files = changed.filter(function decidesFindings(path: string,): boolean {
    return isConfigurationPath({ path, },)
      || (path.startsWith(CHECK_PROGRAMS_PREFIX,) && (!path.endsWith(TEST_SUFFIX,)))
      || configurations.some(function names(configuration: Configuration,): boolean {
        return isNamedByOption({
          configuration,
          path,
        },);
      },);
  },);
  if (!changed.includes(LOCK_PATH,)) return files;
  return [
    ...files,
    ...await lockChangesOf({
      since,
      cwd,
      run,
    },),
  ];
}

//endregion Telling which changes matter
