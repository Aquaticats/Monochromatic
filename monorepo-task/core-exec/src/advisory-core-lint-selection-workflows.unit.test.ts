/**
 Checks that the changed-file selection of the push-checks lint step picks a workflow file.

 `.github/workflows/advisory-core.yml`'s `Static changed paths` step linted the files a pull request changed with
 `monochromatic-lint`, and it named only `*.md`, `*.mdx` and `*.rs`. So a workflow file that changes was never linted where
 changes are checked, and a step of one that breaks a `shell/` rule was reported only on `main`, after the merge: issue
 6706's `Smoke-run the binaries` step held three pipes against the file's ratchet for three days that way. That workflow was
 deleted on 2026-12-06, and the selection is now `STATIC_PATHSPECS` in
 `package/monorepo-task/core-exec/src/ci-push-checks-lint-files.ts`, run by the `lint` check of
 `.github/workflows/push-checks.yml`.

 The program's own pathspec words are read through the built artifact and then used against a real Git repository of the
 fixture's own, so what is checked is the selection the step makes and not a copy of it. A file kind the step does not
 name is asserted too: a selection that linted everything on every pull request would cost every pull request the whole
 tree.

 One file of each linted kind is committed, then changed, and the diff between the two commits is read through the step's
 own words. The fixture's `git` is the standing one: this machine's `git` on `PATH` is the wrapper, which hands a commit to
 the commit service of its checkout and has this account's manager start one
 (`package/test-harness/core/src/git-fixture-environment-for-tests.ts`), so the fixture is given a search path of the
 system's own directories and neither place that names this session.
 */
import { execFile, } from 'node:child_process';
import {
  mkdir,
  mkdtemp,
  rm,
  writeFile,
} from 'node:fs/promises';
import { homedir } from 'node:os';
import {
  dirname,
  join,
} from 'node:path';
import { promisify, } from 'node:util';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  fixtureGitEnvironment,
  standingGitProgram,
} from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';

import { STATIC_PATHSPECS, } from '../dist/final/node/ci-push-checks-testing.mjs';

//region Reading the step's selection

/**
 The pathspec words the lint step selects with, read through the built artifact the workflow runs.

 They are the program's own constants rather than a copy of them: what the cases below drive against Git is exactly what
 the `lint` check hands it.
 */
const selectionWords: readonly string[] = STATIC_PATHSPECS;

//endregion

//region A repository of one file per kind

/**
 Permission bits that give the owner alone access.
 */
const ownerOnlyMode = 0o700;

/**
 Scratch parent of every fixture directory, never the system temporary directory (`AGENTS.md`, rule `ATH`).
 */
const scratchParent = join(
  homedir(),
  'temp',
  'agent',
);

/**
 The environment a fixture's `git` runs with: the system's own programs, no user configuration, a committer of the
 fixture's own, and neither `DBUS_SESSION_BUS_ADDRESS` nor `XDG_RUNTIME_DIR`, so no commit of the fixture can reach this
 account's manager.

 @param home - the fixture's own home folder

 @returns the variables every `git` call of the fixture is given

 @example
 ```ts
 gitEnvironment({ home: '/w/fixture' });
 ```
 */
function gitEnvironment({ home, }: { readonly home: string; },): NodeJS.ProcessEnv {
  return {
    ...fixtureGitEnvironment(),
    HOME: home,
    GIT_AUTHOR_NAME: 'a fixture of the changed-file control',
    GIT_AUTHOR_EMAIL: 'fixture@example.invalid',
    GIT_COMMITTER_NAME: 'a fixture of the changed-file control',
    GIT_COMMITTER_EMAIL: 'fixture@example.invalid',
    GIT_AUTHOR_DATE: '2026-11-29T00:00:00+00:00',
    GIT_COMMITTER_DATE: '2026-11-29T00:00:00+00:00',
  };
}

/**
 `execFile` with a promise result, typed through Node's own adapter contract, because the generic `promisify(execFile)`
 form trips `strict-void-return` (`doc/troubleshooting/oxlint-promisify-void-return.md`).
 */
const promisifyExecFile: (original: typeof execFile,) => typeof execFile.__promisify__ = promisify;

/**
 Runs `git` without a shell and waits for it to end.
 */
const execFileAsync: typeof execFile.__promisify__ = promisifyExecFile(execFile,);

/**
 Runs one `git` command of the fixture.

 @param options - the repository, the environment, and the words after `git`

 @returns what it printed on standard output

 @throws Error when git refused, with what it printed on standard error

 @example
 ```ts
 await gitOf({ repository, environment, args: ['status', '--short'] });
 ```
 */
async function gitOf({
  repository,
  environment,
  args,
}: {
  readonly repository: string;
  readonly environment: NodeJS.ProcessEnv;
  readonly args: readonly string[];
},): Promise<string> {
  try {
    /**
     What the command printed, which is the answer this reads.
     */
    const done = await execFileAsync(
      standingGitProgram,
      [...args,],
      {
        cwd: repository,
        env: environment,
        encoding: 'utf8',
      },
    );
    return done.stdout;
  }
  catch (caught) {
    if (((typeof caught) !== 'object') || (caught === null))
      throw caught;
    /**
     The failure in the shape this reads.
     */
    const failure: object = caught;
    throw new Error(
      `git ${args.join(' ',)} refused in ${repository}: `
        + `${String(Reflect.get(failure, 'stderr',) ?? '')}${String(Reflect.get(failure, 'message',) ?? '')}`,
      { cause: caught, },
    );
  }
}

/**
 One file of the fixture, by the path it holds inside the repository and the text it is committed with first.
 */
type FixtureFile = {
  /**
   The path inside the repository, which is what a pathspec is matched against.
   */
  readonly path: string;
  /**
   What the file holds before the second commit, which is the text the first commit holds.
   */
  readonly first: string;
  /**
   What the file holds after the second commit, which is the change the selection is about.
   */
  readonly second: string;
};

/**
 Every kind of file the changed-file step names, one file each, and one kind it does not name.

 The unnamed file is a TypeScript source: a selection that linted it would lint the whole tree on every pull request,
 because a repository change touches one.
 */
const fixtureFiles: readonly FixtureFile[] = [
  {
    path: '.github/workflows/fixture.yml',
    first: 'name: a fixture workflow\non: push\n',
    second: 'name: a fixture workflow, changed\non: push\n',
  },
  {
    path: '.github/actions/fixture/action.yml',
    first: 'name: a fixture action\nruns:\n  using: composite\n  steps: []\n',
    second: 'name: a fixture action, changed\nruns:\n  using: composite\n  steps: []\n',
  },
  {
    path: 'docs/fixture.md',
    first: '# a fixture document\n',
    second: '# a fixture document, changed\n',
  },
  {
    path: 'docs/fixture.mdx',
    first: '# a fixture document with jsx\n',
    second: '# a fixture document with jsx, changed\n',
  },
  {
    path: 'src/fixture.rs',
    first: '// a fixture source\n',
    second: '// a fixture source, changed\n',
  },
  {
    path: 'src/fixture.ts',
    first: '// a fixture source of a kind the step does not name\n',
    second: '// a fixture source of a kind the step does not name, changed\n',
  },
];

/**
 A fixture repository, its two commits, and what the step's words selected between them.
 */
type Fixture = AsyncDisposable & {
  /**
   The repository's own directory.
   */
  readonly repository: string;
  /**
   The commit every file was first written in.
   */
  readonly before: string;
  /**
   The commit every file was changed in.
   */
  readonly after: string;
};

/**
 Creates a repository holding one file of each kind, then changes every one of them.

 @returns the fixture; declare it with `await using`

 @example
 ```ts
 await using fixture = await createFixture();
 ```
 */
async function createFixture(): Promise<Fixture> {
  await mkdir(
    scratchParent,
    {
      recursive: true,
      mode: ownerOnlyMode,
    },
  );
  /**
   The repository's own directory.
   */
  const repository = await mkdtemp(join(
    scratchParent,
    'advisory-core-selection-',
  ),);
  /**
   The variables every `git` call of this fixture is given.
   */
  const environment = gitEnvironment({ home: repository, },);
  await gitOf({
    repository,
    environment,
    args: [
      'init',
      '--initial-branch=main',
    ],
  },);
  await Promise.all(fixtureFiles.map(async function writeFirst(file,): Promise<void> {
    /**
     The file's path in the repository.
     */
    const path = join(
      repository,
      file.path,
    );
    await mkdir(
      dirname(path,),
      { recursive: true, },
    );
    await writeFile(
      path,
      file.first,
    );
  },));
  await gitOf({
    repository,
    environment,
    args: ['add', '--all',],
  },);
  await gitOf({
    repository,
    environment,
    args: ['commit', '--message', 'every kind of file, first',],
  },);
  await Promise.all(fixtureFiles.map(async function writeSecond(file,): Promise<void> {
    await writeFile(
      join(
        repository,
        file.path,
      ),
      file.second,
    );
  },));
  await gitOf({
    repository,
    environment,
    args: ['add', '--all',],
  },);
  await gitOf({
    repository,
    environment,
    args: ['commit', '--message', 'every kind of file, changed',],
  },);
  return {
    repository,
    before: (await gitOf({
      repository,
      environment,
      args: ['rev-parse', 'HEAD~1',],
    },)).trim(),
    after: (await gitOf({
      repository,
      environment,
      args: ['rev-parse', 'HEAD',],
    },)).trim(),
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(
        repository,
        {
          recursive: true,
          force: true,
        },
      );
    },
  };
}

/**
 What the lint step's pathspec words select between the fixture's two commits.

 @param options - the fixture and the words the program selects with

 @returns the selected paths, one per line

 @example
 ```ts
 await selectedFiles({ fixture, words: selectionWords });
 ```
 */
async function selectedFiles({
  fixture,
  words,
}: {
  readonly fixture: Fixture;
  readonly words: readonly string[];
},): Promise<readonly string[]> {
  /**
   The environment the fixture's own `git` runs with, which is rebuilt here so this call and the fixture's commits are
   the same world.
   */
  const environment = gitEnvironment({ home: fixture.repository, },);
  return (await gitOf({
    repository: fixture.repository,
    environment,
    args: [
      'diff',
      '--name-only',
      fixture.before,
      fixture.after,
      '--',
      ...words,
    ],
  },)).split('\n',)
    .filter(function hasText(line,) {
      return line !== '';
    },);
}

//endregion

await describe({
  name: '',
  children: [
    describe({
      name: 'the changed-file selection of the lint check',
      children: [
        it({
          name: 'names at least one pathspec, so a selection that reads nothing cannot pass',
          fn: async () => {
            expect(selectionWords.length,).toBeGreaterThan(0,);
          },
        },),
        it({
          name: 'picks a changed workflow file, and every other kind of file the linter reads',
          fn: async () => {
            await using fixture = await createFixture();
            /**
             What the program's own words selected between the fixture's two commits.
             */
            const selected = await selectedFiles({
              fixture,
              words: selectionWords,
            },);
            /**
             Every kind the program's own words must pick: the file paths of this fixture whose extension the
             `monochromatic-lint` run lints.
             */
            const mustBeSelected = fixtureFiles
              .filter(function isLinted(file,) {
                return file.path.endsWith('.yml',) || file.path.endsWith('.md',)
                  || file.path.endsWith('.mdx',) || file.path.endsWith('.rs',);
              },)
              .map(function pathOf(file,) {
                return file.path;
              },);
            expect(selected.toSorted(),).toStrictEqual(mustBeSelected.toSorted(),);
          },
        },),
      ],
    },),
  ],
},);
