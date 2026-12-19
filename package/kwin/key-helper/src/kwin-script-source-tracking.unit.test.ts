/**
 Guards that the root `.gitignore` still re-includes the two files the KWin
 script cannot ship without.

 The repository's blanket `*.js` and `metadata.json` patterns match both, so
 only a negating line keeps them addable. An already-tracked file that Git stops
 seeing is still committed, and the loss appears only once the file is deleted
 and recreated, so nothing fails visibly without this guard.

 Git is asked in a disposable repository holding the root `.gitignore`, rather
 than the checkout's Git metadata: a moved package or an edited pattern fails
 here instead of in a fresh clone, and the sandbox needs only the `.gitignore`
 file itself.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  fixtureGitEnvironment,
  standingGitProgram,
} from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';
import { execFileSync, } from 'node:child_process';
import {
  copyFileSync,
  existsSync,
  mkdirSync,
} from 'node:fs';
import {
  dirname,
  join,
  relative,
} from 'node:path';

//region Repository root
// The root is found by walking the filesystem for the `.gitignore` under guard,
// which Pants carries into a sandbox, rather than for `.git`, which it does not.

/** Raised when the walk from this file reaches the filesystem root without a `.gitignore` entry. */
class RepositoryRootNotFoundError extends Error {
  /**
   @param startDirectory - directory the search started in
   */
  constructor(startDirectory: string,) {
    super(`no .gitignore entry in any directory above ${startDirectory}`,);
    this.name = 'RepositoryRootNotFoundError';
  }
}

/**
 Finds the repository root by walking up to the nearest `.gitignore` file.

 @param startDirectory - directory to search from, this test file's own by default

 @returns absolute path of the directory holding the root `.gitignore`

 @throws {@link RepositoryRootNotFoundError} when no ancestor holds `.gitignore`
 */
function repositoryRootFrom(startDirectory: string,): string {
  if (existsSync(join(startDirectory, '.gitignore',),)) {
    return startDirectory;
  }
  const parent = dirname(startDirectory,);
  if (parent === startDirectory) {
    throw new RepositoryRootNotFoundError(startDirectory,);
  }
  return repositoryRootFrom(parent,);
}

/** Repository root, the directory the `.gitignore` under guard sits in. */
const repositoryRoot = repositoryRootFrom(import.meta.dirname,);

//endregion Repository root

//region Files under guard
// The package's KWin script folder and the two files the blanket ignore
// patterns would hide from a fresh clone.

/** The KWin script package this test's package ships beside its daemon. */
const kwinScriptDirectory = join(import.meta.dirname, '..', 'kwin-script',);

/**
 The KWin script files that the blanket `*.js` and `metadata.json` patterns
 would hide without a negating line.

 `contents/code/main.js` is the `X-Plasma-MainScript` that `metadata.json` names,
 so a clone missing either one installs a script Plasma cannot run.
 */
const filesTheBlanketPatternsMatch = ['contents/code/main.js', 'metadata.json',] as const;

//endregion Files under guard

//region Reading the pattern

/**
 Reports the last `.gitignore` pattern Git applies to a path, tracked or not.

 `--no-index` makes Git report the pattern even though the path is tracked,
 which is exactly the state a broken negation hides.

 @param repositoryPath - path relative to the repository root

 @param cwd - disposable repository holding the root `.gitignore`

 @param environment - fixture Git environment that keeps this account's commit service away

 @returns the pattern Git reports for the path

 @example
 ```ts
 expect(reportedPattern('package/kwin/key-helper/kwin-script/metadata.json', cwd, env)).toBe('!/package/kwin/key-helper/kwin-script/metadata.json');
 ```
 */
function reportedPattern(repositoryPath: string, cwd: string, environment: NodeJS.ProcessEnv,): string {
  const [verdict,] = execFileSync(
    standingGitProgram,
    ['check-ignore', '--no-index', '--verbose', '--', repositoryPath,],
    { cwd, encoding: 'utf8', env: environment, },
  ).split('\t',);
  // `<source>:<line>:<pattern>`; a pattern may itself hold a colon, so only the
  // first two separators are dropped.
  return (verdict ?? '').split(':',).slice(2,).join(':',);
}

//endregion Reading the pattern

//region Cases
// One case per file, which must stay tracked and keep the negation that names
// its own repository path.

await describe({
  name: 'the root .gitignore keeps the KWin script addable',
  children: filesTheBlanketPatternsMatch.map((file,) => it({
    name: `re-includes ${file}`,
    fn: async () => {
      await using disposable = await usingTempDirectory({ prefix: 'kwin-script-tracking-', },);
      const environment = fixtureGitEnvironment();
      const repositoryPath = relative(
        repositoryRoot,
        join(
          kwinScriptDirectory,
          file,
        ),
      );
      execFileSync(
        standingGitProgram,
        ['init', '--quiet',],
        { cwd: disposable.path, stdio: 'ignore', env: environment, },
      );
      copyFileSync(
        join(
          repositoryRoot,
          '.gitignore',
        ),
        join(
          disposable.path,
          '.gitignore',
        ),
      );
      const targetPath = join(
        disposable.path,
        repositoryPath,
      );
      mkdirSync(
        dirname(targetPath,),
        { recursive: true, },
      );
      copyFileSync(
        join(
          kwinScriptDirectory,
          file,
        ),
        targetPath,
      );
      // Git adds the file without `--force` only while the negation keeps it
      // addable, and the index then lists it as the fresh clone needs.
      expect(() => execFileSync(
        standingGitProgram,
        ['add', '--', repositoryPath,],
        { cwd: disposable.path, stdio: 'ignore', env: environment, },
      ),).not.toThrow();
      expect(() => execFileSync(
        standingGitProgram,
        ['ls-files', '--error-unmatch', '--', repositoryPath,],
        { cwd: disposable.path, stdio: 'ignore', env: environment, },
      ),).not.toThrow();
      const pattern = reportedPattern(repositoryPath, disposable.path, environment,);
      // The negation has to name this repository-relative path, so moving the
      // package fails here instead of silently re-ignoring the files.
      expect(pattern,).toBe(`!/${repositoryPath}`,);
    },
  },)),
},);

//endregion Cases
