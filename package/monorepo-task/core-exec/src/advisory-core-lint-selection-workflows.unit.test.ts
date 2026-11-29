/**
 Checks that the changed-file selection of `.github/workflows/advisory-core.yml` picks a workflow file.

 That workflow's `Static changed paths` step lints the files a pull request changed with `monochromatic-lint`, and it named
 only `*.md`, `*.mdx` and `*.rs`. So a workflow file that changes is never linted where changes are checked, and a step of
 one that breaks a `shell/` rule is reported only on `main`, after the merge: issue 6706's `Smoke-run the binaries` step
 held three pipes against the file's ratchet for three days that way.

 The step's own pathspec words are read from the workflow and then used against a real Git repository of the fixture's
 own, so what is checked is the selection the step makes and not a copy of it. A file kind the step does not name is
 asserted too: a selection that linted everything on every pull request would cost every pull request the whole tree.

 One file of each linted kind is committed, then changed, and the diff between the two commits is read through the step's
 own words. The fixture's `git` is the standing one: this machine's `git` on `PATH` is the wrapper, which hands a commit to
 the commit service of its checkout and has this account's manager start one
 (`package/git-policy/cli/bin/fixture-git-environment-for-tests.ts`), so the fixture is given a search path of the
 system's own directories and neither place that names this session.
 */
import { execFile, } from 'node:child_process';
import {
  mkdir,
  mkdtemp,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { homedir } from 'node:os';
import {
  dirname,
  join,
} from 'node:path';
import { fileURLToPath } from 'node:url';
import { promisify, } from 'node:util';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

//region Reading the step's selection

/**
 The workflow whose changed-file selection this checks.
 */
const workflowPath = '.github/workflows/advisory-core.yml';

/**
 The command the step selects its files with, whose words after `--` are the selection.
 */
const diffCommand = 'git diff --name-only';

/**
 The repository root, which a test file does not run from: a test file runs from its package folder.
 */
const repositoryRoot = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 The workflow's lines with every backslash continuation joined into the one command it spells.

 A command the step writes over three lines is one command to the shell, and the words this control reads are the words
 that command names, so the join happens before anything is searched for.

 @param text - the workflow's text

 @returns one entry per command, with a continued command on the line where it starts

 @example
 ```ts
 joinedContinuations('git diff -- \\n  -- \'*.md\'');
 ```
 */
export function joinedContinuations(text: string,): readonly string[] {
  /**
   Every command of the text, as one line each.
   */
  const commands: string[] = [];
  for (const physical of text.split('\n',)) {
    /**
     The line before this one, when that line said the command goes on.
     */
    const previous = commands.at(-1,);
    if ((previous !== undefined) && previous.endsWith('\\',)) {
      commands[commands.length - 1] = `${previous.slice(0, -1,)} ${physical.trim()}`;
      continue;
    }
    commands.push(physical.trim(),);
  }
  return commands;
}

/**
 The single-quoted words of one text, in the order it holds them.

 @param text - the text to read

 @returns the words between pairs of single quotes, and nothing for a quote that is never closed

 @example
 ```ts
 singleQuotedWords({ text: "git diff -- '*.md' '.github/workflows/*.yml'" });
 ```
 */
export function singleQuotedWords({ text, }: { readonly text: string; },): readonly string[] {
  /**
   The words read so far.
   */
  const words: string[] = [];
  /**
   Where the reading is: the index of the next character to look at, which only moves forward.
   */
  let at = 0;
  while (at < text.length) {
    /**
     Where the next quoted word opens.
     */
    const open = text.indexOf(
      "'",
      at,
    );
    if (open === (-1)) break;
    /**
     Where that word closes.
     */
    const close = text.indexOf(
      "'",
      open + 1,
    );
    if (close === (-1)) break;
    words.push(text.slice(
      open + 1,
      close,
    ),);
    at = close + 1;
  }
  return words;
}

/**
 The pathspec words of the workflow's changed-file step.

 @param workflow - the workflow's text

 @returns the words after the `--` of the selection command, each written as the step writes it

 @throws Error when the workflow holds no selection command or that command names no pathspec, because a control that
 read nothing would pass every tree

 @example
 ```ts
 selectionWordsOf('mapfile -t files < <(git diff --name-only "$base" "$sha" -- \'*.md\')');
 ```
 */
export function selectionWordsOf(workflow: string,): readonly string[] {
  /**
   The `run:` command of the changed-file step, which is the one command of the workflow holding the selection.
   */
  const command = joinedContinuations(workflow,)
    .find(function selectsFiles(candidate,) {
      return candidate.includes(diffCommand,);
    },);
  if (command === undefined)
    throw new Error(`${workflowPath} holds no \`${diffCommand}\` command, so nothing selects a changed file`);
  /**
   The command's words after the `--` that ends its revisions.
   */
  const afterSeparator = command.slice(command.indexOf(' -- ',) + ' -- '.length,);
  /**
   Every pathspec the command names, in the order it names them: each is the text between one pair of single quotes,
   read left to right so the reading is one linear pass with no pattern to match.
   */
  const words = singleQuotedWords({ text: afterSeparator, },);
  if (words.length === 0)
    throw new Error(`${workflowPath}'s \`${diffCommand}\` names no pathspec, so nothing is linted`);
  return words;
}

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
    HOME: home,
    PATH: '/usr/bin:/bin',
    GIT_CONFIG_NOSYSTEM: '1',
    GIT_CONFIG_GLOBAL: '/dev/null',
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
      'git',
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
 What the workflow's own pathspec words select between the fixture's two commits.

 @param options - the fixture and the words the workflow names

 @returns the selected paths, one per line

 @example
 ```ts
 await selectedFiles({ fixture, words: selectionWordsOf(workflow) });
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
      name: selectionWordsOf.name,
      children: [
        it({
          name: 'reads the words the workflow\'s changed-file step selects with, and refuses a workflow that names none',
          fn: async () => {
            /**
             The workflow this control is about, read as text because a workflow is checked as the runner reads it.
             */
            const workflow = await readFile(
              join(
                repositoryRoot,
                workflowPath,
              ),
              'utf8',
            );
            expect(selectionWordsOf(workflow,).length,).toBeGreaterThan(0,);
            /**
             What a workflow whose step names no pathspec answers, which is a refusal rather than an empty selection.
             */
            let caught: unknown;
            try {
              selectionWordsOf('      run: git diff --name-only "$base" "$sha" --\n',);
            }
            catch (error) {
              caught = error;
            }
            expect((caught as Error).message,).toContain('names no pathspec',);
          },
        },),
      ],
    },),

    describe({
      name: 'the changed-file selection of advisory-core',
      children: [
        it({
          name: 'picks a changed workflow file, and every other kind of file the linter reads',
          fn: async () => {
            /**
             The words the workflow itself selects with.
             */
            const words = selectionWordsOf(await readFile(
              join(
                repositoryRoot,
                workflowPath,
              ),
              'utf8',
            ),);
            await using fixture = await createFixture();
            /**
             What those words selected between the fixture's two commits.
             */
            const selected = await selectedFiles({
              fixture,
              words,
            },);
            /**
             Every kind the workflow's own words must pick: the file paths of this fixture whose extension the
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
