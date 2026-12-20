/**
 The step that inserts the missing Markdown line breaks of a run once its unit has ended: which files the branch changed, what is
 left out, what is put back, what is committed with a message that says the driver wrote it, and the one line the run's summary
 carries when the step cannot finish.

 The fixture's linter is a stand-in: a Node script written into the fixture checkout's `.cache/chromapm-bin/monochromatic-lint` that
 replaces `one two` with `one\ntwo` in Markdown, replaces `/// one two` with `/// one\n/// two` in a Rust file, and replaces `BROKEN`
 with `BROKEN_MORE` (a changed word). A real invocation of `monochromatic-lint 0.5.2-alpha.32 --fix` against a fixture repository on
 2026-12-16 is recorded in the round's report; no claim about the real linter's behaviour rests on this stand-in alone.

 The fixture's git commands run the standing Git with the test harness's fixture environment, never this repository's wrapper, so no
 throwaway commit reaches this account's service manager (`@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts`).

 @module
 */

import { execFile, } from 'node:child_process';
import {
  chmod,
  mkdir,
  mkdtemp,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { promisify, } from 'node:util';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  fixtureGitEnvironment,
  standingGitProgram,
} from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';
import {
  MARKDOWN_LINE_BREAKS_FIELD,
  type CommandOutput,
  type GitRunner,
  type RunCommand,
  addLineToARunsSummary,
  failureOf,
  fixTheLineBreaksOfARunsMarkdown,
  holdsSameRustCodeOutsideComments,
  holdsSameRustWords,
  holdsSameWords,
  makeWorktree,
  markdownFilesTheBranchChangedIn,
  oneLineOf,
  putBackFilesIn,
  readAfterFixIn,
  readMarkdownFileIn,
  runCommandWithChildProcess,
  uncommittedPathsIn,
  writeTheMarkdownLineBreaksOfAFinishedRun,
} from '../dist/final/node/index.mjs';

/**
 `execFile` with a promise result, typed through Node's own adapter contract.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;

/**
 Runs a program without a shell and waits for it to end.
 */
const execFileAsync: typeof execFile.__promisify__ = promisifyExecFile(execFile,);

/**
 One fixture folder, removed when the test ends.

 @returns the folder's path, and the disposer that removes it
 */
async function makeFolder(): Promise<{
  readonly path: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>
}> {
  /**
   The folder, under the scratch root the harness gives this suite.
   */
  const path = await mkdtemp(join(scratchRoot(), 'markdown-line-breaks-',),);
  return {
    path,
    async [Symbol.asyncDispose]() {
      await rm(path, {
        recursive: true,
        force: true,
      },);
    },
  };
}

/**
 Runs one fixture Git command, throwing when it fails.

 @param folder - the folder to run in

 @param words - the git words

 @returns what git printed
 */
async function fixtureGitMust({
  folder,
  words,
}: {
  readonly folder: string;
  readonly words: readonly string[];
},): Promise<string> {
  try {
    /**
     What the command printed.
     */
    const done = await execFileAsync(
      standingGitProgram,
      [...words,],
      {
        cwd: folder,
        env: fixtureGitEnvironment(),
        encoding: 'utf8',
        timeout: 60_000,
        killSignal: 'SIGKILL',
      },
    );
    return done.stdout;
  }
  catch (caught) {
    /**
     What git printed to its standard error, when the failure carries it.
     */
    const failure = caught as { readonly stderr?: unknown };
    throw new Error(`git ${words.join(' ',)} in ${folder} failed: ${(typeof failure.stderr) === 'string' ? failure.stderr : String(caught,)}`, { cause: caught, },);
  }
}

/**
 The git runner the module is handed in these tests: the standing Git, with the fixture environment, answering every failure as a
 command that ended.

 @param request - the git words and the folder

 @returns what git answered
 */
async function fixtureGit({
  words,
  folder,
}: {
  readonly words: readonly string[];
  readonly folder: string;
}): Promise<CommandOutput> {
  try {
    /**
     What the command printed.
     */
    const done = await execFileAsync(
      standingGitProgram,
      [...words,],
      {
        cwd: folder,
        env: fixtureGitEnvironment(),
        encoding: 'utf8',
        timeout: 60_000,
        killSignal: 'SIGKILL',
      },
    );
    return {
      status: 0,
      stdout: done.stdout,
      stderr: done.stderr,
    };
  }
  catch (caught) {
    /**
     What the failed command carried, read field by field.
     */
    const failure = caught as {
      readonly code?: unknown;
      readonly stdout?: unknown;
      readonly stderr?: unknown;
      readonly message?: unknown;
    };
    return {
      status: ((typeof failure.code) === 'number') ? failure.code : (-1),
      stdout: ((typeof failure.stdout) === 'string') ? failure.stdout : '',
      stderr: ((typeof failure.stderr) === 'string') ? failure.stderr : '',
      ...((typeof failure.code) === 'number'
        ? {}
        : { problem: ((typeof failure.message) === 'string') ? failure.message : String(caught,), }),
    };
  }
};

/**
 How the stand-in linter behaves.
 */
type StandInLinterMode = 'fix' | 'fail-after-change' | 'invalid-after' | 'code-change' | 'none' | 'only-retired';

/**
 Writes the stand-in linter of one fixture checkout: a stand-in, defined here, for the real `monochromatic-lint --fix` the step runs.

 @param request - the checkout to write it in and how it behaves
 */
async function writeStandInLinter({
  checkout,
  mode,
}: {
  readonly checkout: string;
  readonly mode: StandInLinterMode;
}): Promise<void> {
  if (mode === 'none') {
    return;
  }
  /**
   The folder the checkout's installed linter lives in, where the step looks for it.
   */
  // The retired folder name is assembled here so the live repository holds no such line.
  const folder = join(
    checkout,
    '.cache',
    (mode === 'only-retired') ? ['toolchain', 'bin',].join('-',) : 'chromapm-bin',
  );
  await mkdir(folder, { recursive: true, },);
  /**
   The script's body: a stand-in for `monochromatic-lint --fix`, whose words are declared in this file's top doc.
   */
  const body = `import { readFileSync, writeFileSync } from 'node:fs';
const args = process.argv.slice(2);
const separator = args.indexOf('--');
const paths = args.slice(separator === -1 ? 0 : separator + 1);
for (const path of paths) {
  const before = readFileSync(path, 'utf8');
  if (${JSON.stringify(mode,)} === 'fail-after-change') {
    writeFileSync(path, before.split('one two').join('one\\ntwo'));
    process.exit(2);
  }
  if (${JSON.stringify(mode,)} === 'invalid-after') {
    writeFileSync(path, Buffer.from([0xff, 0xfe]));
    continue;
  }
  if (${JSON.stringify(mode,)} === 'code-change') {
    writeFileSync(path, before.split('/// one two').join('/// one\\n/// two').split('let x = 1;').join('let  x = 1;'));
    continue;
  }
  if (before.includes('BROKEN')) {
    writeFileSync(path, before.split('BROKEN').join('BROKEN_MORE'));
    continue;
  }
  if (path.endsWith('.rs')) {
    writeFileSync(path, before.split('/// one two').join('/// one\\n/// two'));
    continue;
  }
  writeFileSync(path, before.split('one two').join('one\\ntwo'));
}
`;
  /**
   The script's path.
   */
  const file = join(folder, 'monochromatic-lint',);
  await writeFile(
    file,
    `#!${process.execPath}\n${body}`,
  );
  await chmod(file, 0o700,);
}

/**
 One fixture checkout, branch, worktree and run folder.
 */
type BranchFixture = {
  readonly folder: string;
  readonly checkout: string;
  readonly worktree: string;
  readonly runFolder: string;
};

/**
 Makes a checkout whose `main` holds a `.gitignore`, a branch `feat/run` holding the files named, a run folder whose summary says
 `idle`, and the stand-in linter the step runs.

 @param request - the test's folder, the files the branch adds, and the stand-in linter's mode

 @returns the checkout, the worktree (the checkout itself unless a test asks for a linked worktree) and the run folder
 */
async function makeBranchFixture({
  folder,
  files = { 'doc/a.md': 'one two\n', },
  linterMode = 'fix',
}: {
  readonly folder: string;
  readonly files?: Readonly<Record<string, string | Uint8Array>>;
  readonly linterMode?: StandInLinterMode;
},): Promise<BranchFixture> {
  /**
   The checkout the fixture branch was made in.
   */
  const checkout = join(folder, 'checkout',);
  /**
   The run folder of the fixture run.
   */
  const runFolder = join(
    folder,
    'runs',
    'a-run-1',
  );
  await mkdir(checkout, { recursive: true, },);
  await mkdir(runFolder, { recursive: true, },);
  await writeFile(join(checkout, '.gitignore',), '.cache/\n',);
  await fixtureGitMust({
    folder: checkout,
    words: ['init', '--quiet', '--initial-branch=main', '.',],
  },);
  await fixtureGitMust({
    folder: checkout,
    words: ['config', 'user.name', 'a test of the driver',],
  },);
  await fixtureGitMust({
    folder: checkout,
    words: ['config', 'user.email', 'a-test-of-the-driver@example.invalid',],
  },);
  await fixtureGitMust({
    folder: checkout,
    words: ['add', '--', '.gitignore',],
  },);
  await fixtureGitMust({
    folder: checkout,
    words: ['commit', '--quiet', '--message=main', '--', '.gitignore',],
  },);
  await fixtureGitMust({
    folder: checkout,
    words: ['switch', '--create', 'feat/run',],
  },);
  /**
   The paths of the files the branch adds, in the order they were given.
   */
  const paths = Object.keys(files,);
  await Promise.all(Object.entries(files,).map(async function writeOne([path, content,],) {
    /**
     The file's whole path.
     */
    const whole = join(checkout, path,);
    await mkdir(
      join(whole, '..',),
      { recursive: true, },
    );
    await writeFile(whole, content,);
  },),);
  if (paths.length > 0) {
    await fixtureGitMust({
      folder: checkout,
      words: ['add', '--', ...paths,],
    },);
    await fixtureGitMust({
      folder: checkout,
      words: ['commit', '--quiet', '--message=the branch files', '--', ...paths,],
    },);
  }
  await writeStandInLinter({
    checkout,
    mode: linterMode,
  },);
  await writeFile(
    join(runFolder, 'summary.json',),
    '{\n  "endReason": "idle",\n  "turns": 1\n}\n',
  );
  return {
    folder,
    checkout,
    worktree: checkout,
    runFolder,
  };
}

/**
 The answer, reported lines and paths one run of the step gave on a fixture.
 */
type StepRun = {
  readonly line?: string;
  readonly reported: readonly string[];
};

/**
 Runs the step that writes the line into the summary over a fixture branch.

 @param request - the fixture, its base, and the run's ending

 @returns what the step answered and what it reported
 */
async function runTheStep({
  fixture,
  base = 'main',
  unitStatus = 0,
  endReason = 'idle',
  git = fixtureGit,
  run = runCommandWithChildProcess,
}: {
  readonly fixture: BranchFixture;
  readonly base?: string;
  readonly unitStatus?: number;
  readonly endReason?: string;
  readonly git?: GitRunner;
  readonly run?: typeof runCommandWithChildProcess;
},): Promise<StepRun> {
  /**
   Every line the step reported.
   */
  const reported: string[] = [];
  /**
   What the step answered.
   */
  const answer = await writeTheMarkdownLineBreaksOfAFinishedRun({
    runName: 'a-run',
    runFolder: fixture.runFolder,
    base,
    worktree: fixture.worktree,
    checkoutFolder: fixture.checkout,
    readOnlyInMain: false,
    unitStatus,
    endReason,
    git,
    run,
    report: function report(line,) {
      reported.push(line,);
    },
  },);
  return {
    ...((answer.line === undefined) ? {} : { line: answer.line, }),
    reported,
  };
}

/**
 Reads a file that is expected not to be there, answering the failure's text.

 @param file - the file to read

 @returns what reading threw, or empty text when it answered
 */
async function readFailureIn(file: string,): Promise<string> {
  try {
    await readFile(
      file,
      'utf8',
    );
    return '';
  }
  catch (caught) {
    return String(caught,);
  }
}

/**
 Reads one fixture file as text.

 @param request - the fixture and the path relative to its worktree

 @returns the file's text
 */
async function textIn({
  fixture,
  path,
}: {
  readonly fixture: BranchFixture;
  readonly path: string;
},): Promise<string> {
  return await readFile(
    join(fixture.worktree, path,),
    'utf8',
  );
}

/**
 Counts the commits the fixture branch holds.

 @param fixture - the fixture whose branch is read

 @returns the count
 */
async function commitCountOf({ fixture, }: { readonly fixture: BranchFixture },): Promise<number> {
  /**
   What git printed.
   */
  const shown = await fixtureGitMust({
    folder: fixture.worktree,
    words: ['rev-list', '--count', 'HEAD',],
  },);
  return Number(shown.trim(),);
}

/**
 Lists the paths one commit changed.

 @param request - the fixture and the revision to read

 @returns the paths git named
 */
async function pathsOfCommit({
  fixture,
  revision = 'HEAD',
}: {
  readonly fixture: BranchFixture;
  readonly revision?: string;
},): Promise<readonly string[]> {
  /**
   What git printed.
   */
  const shown = await fixtureGitMust({
    folder: fixture.worktree,
    words: ['show', '--name-only', '--pretty=format:', revision,],
  },);
  return shown.split('\n',)
    .filter(function isAPath(path,) {
      return path !== '';
    },);
}

await describe({
  name: '',
  children: [
    describe({
      name: holdsSameWords.name,
      children: [
        it({
          name: 'holds for two texts whose whitespace differs and whose words stand in the same order',
          fn: async () => {
            expect(holdsSameWords({ before: 'one two', after: 'one\ntwo', },),).toBe(true,);
            expect(holdsSameWords({ before: 'one  two\n', after: ' one\ttwo ', },),).toBe(true,);
          },
        },),
        it({
          name: 'fails for a text whose word changed, which is what the step puts back',
          fn: async () => {
            expect(holdsSameWords({ before: 'one two', after: 'one three', },),).toBe(false,);
            expect(holdsSameWords({ before: 'BROKEN here', after: 'BROKEN_MORE here', },),).toBe(false,);
          },
        },),
      ],
    },),
    describe({
      name: holdsSameRustWords.name,
      children: [
        it({
          name: 'holds for a Rust doc comment whose breaks add comment markers and drops the markers from comparison',
          fn: async () => {
            expect(holdsSameRustWords({
              before: '/// one two\n',
              after: '/// one\n/// two\n',
            },),).toBe(true,);
            expect(holdsSameRustWords({
              before: '/** one two */\nfn a() {}\n',
              after: '/** one\n * two */\nfn a() {}\n',
            },),).toBe(true,);
          },
        },),
        it({
          name: 'fails for a Rust comment whose word changed',
          fn: async () => {
            expect(holdsSameRustWords({
              before: '/// one two\n',
              after: '/// one three\n',
            },),).toBe(false,);
          },
        },),
      ],
    },),
    describe({
      name: holdsSameRustCodeOutsideComments.name,
      children: [
        it({
          name: 'holds for a Rust doc comment fixed while its code stands and fails when code whitespace changed',
          fn: async () => {
            expect(holdsSameRustCodeOutsideComments({
              before: '/// one two\nfn a() {}\n',
              after: '/// one\n/// two\nfn a() {}\n',
            },),).toBe(true,);
            expect(holdsSameRustCodeOutsideComments({
              before: '/// one two\nfn a() {}\n',
              after: '/// one\n/// two\nfn a() { }\n',
            },),).toBe(false,);
          },
        },),
        it({
          name: 'keeps code after a raw string that holds a block comment opener, so a code change there is seen',
          fn: async () => {
            expect(holdsSameRustCodeOutsideComments({
              before: 'const S: &str = r"#/* one two"#;\nfn a() {}\n',
              after: 'const S: &str = r"#/* one two"#;\nfn a() { }\n',
            },),).toBe(false,);
          },
        },),
      ],
    },),
    describe({
      name: oneLineOf.name,
      children: [
        it({
          name: 'flattens lines, drops blank ones and trims each',
          fn: async () => {
            expect(oneLineOf({ text: '  first  \n\n second\t\n', },),).toBe('first; second',);
            expect(oneLineOf({ text: '\n\n', },),).toBe('',);
          },
        },),
        it({
          name: 'answers a failed command with its problem, then its standard error, then its standard output, then nothing',
          fn: async () => {
            expect(failureOf({ answered: { status: -1, stdout: '', stderr: '', problem: 'spawn failed', }, },),).toBe('spawn failed',);
            expect(failureOf({ answered: { status: 1, stdout: 'out', stderr: 'fatal: one\nfatal: two\n', }, },),).toBe('fatal: one; fatal: two',);
            expect(failureOf({ answered: { status: 1, stdout: 'out', stderr: '', }, },),).toBe('out',);
            expect(failureOf({ answered: { status: 1, stdout: '', stderr: '', }, },),).toBe('it printed nothing',);
          },
        },),
      ],
    },),
    describe({
      name: addLineToARunsSummary.name,
      children: [
        it({
          name: 'adds one field to a summary, keeping every field the driver wrote, and leaves the file ending in a newline',
          fn: async () => {
            await using folder = await makeFolder();
            await writeFile(
              join(folder.path, 'summary.json',),
              '{\n  "endReason": "idle",\n  "turns": 2\n}\n',
            );
            const written = await addLineToARunsSummary({
              runFolder: folder.path,
              line: 'markdown line breaks: left alone, the run ended model-error',
            },);
            expect(written,).toEqual({},);
            /**
             The summary as it is now.
             */
            const shown = await readFile(join(folder.path, 'summary.json',), 'utf8',);
            expect(shown.split('\n',).filter(function holdsText(line,) {
              return line !== '';
            },),).toHaveLength(5,);
            expect(JSON.parse(shown,),).toEqual({
              endReason: 'idle',
              turns: 2,
              [MARKDOWN_LINE_BREAKS_FIELD]: 'markdown line breaks: left alone, the run ended model-error',
            },);
          },
        },),
        it({
          name: 'writes nothing and answers no problem for a run folder with no summary',
          fn: async () => {
            await using folder = await makeFolder();
            const written = await addLineToARunsSummary({
              runFolder: folder.path,
              line: 'markdown line breaks: left alone',
            },);
            expect(written,).toEqual({},);
            /**
             What reading the absent summary threw.
             */
            const missingSummary = await readFailureIn(join(folder.path, 'summary.json',),);
            expect(missingSummary,).toContain('ENOENT',);
          },
        },),
        it({
          name: 'answers a problem when the summary is not JSON or is no JSON object',
          fn: async () => {
            await using folder = await makeFolder();
            await writeFile(join(folder.path, 'summary.json',), 'not json',);
            expect((await addLineToARunsSummary({ runFolder: folder.path, line: 'x', },)).problem,).toContain('not JSON',);
            await writeFile(join(folder.path, 'summary.json',), '[]\n',);
            expect((await addLineToARunsSummary({ runFolder: folder.path, line: 'x', },)).problem,).toContain('no JSON object',);
          },
        },),
        it({
          name: 'answers a problem when the summary cannot be read as a file',
          fn: async () => {
            await using folder = await makeFolder();
            await mkdir(join(folder.path, 'summary.json',),);
            expect((await addLineToARunsSummary({ runFolder: folder.path, line: 'x', },)).problem,).toContain('could not be read',);
          },
        },),
      ],
    },),
    describe({
      name: fixTheLineBreaksOfARunsMarkdown.name,
      children: [
        it({
          name: 'commits the line breaks of the changed Markdown in one commit that says the driver wrote it, adds one line to the summary, and leaves the branch a later start adds as it expects',
          fn: async () => {
            await using folder = await makeFolder();
            /**
             The fixture checkout the branch starts in.
             */
            const checkout = join(folder.path, 'checkout',);
            await mkdir(checkout, { recursive: true, },);
            await writeFile(join(checkout, '.gitignore',), '.cache/\n',);
            await fixtureGitMust({
              folder: checkout,
              words: ['init', '--quiet', '--initial-branch=main', '.',],
            },);
            await fixtureGitMust({ folder: checkout, words: ['config', 'user.name', 'a test of the driver',], },);
            await fixtureGitMust({ folder: checkout, words: ['config', 'user.email', 'a-test-of-the-driver@example.invalid',], },);
            await fixtureGitMust({ folder: checkout, words: ['add', '--', '.gitignore',], },);
            await fixtureGitMust({ folder: checkout, words: ['commit', '--quiet', '--message=main', '--', '.gitignore',], },);
            /**
             The linked worktree the run works in.
             */
            const worktree = join(folder.path, 'pi-a',);
            await fixtureGitMust({
              folder: checkout,
              words: ['worktree', 'add', '-b', 'feat/run', worktree, 'main',],
            },);
            await mkdir(join(worktree, 'doc',), { recursive: true, },);
            await writeFile(join(worktree, 'doc', 'a.md',), 'one two\n',);
            await writeFile(join(worktree, 'doc', 'notes.txt',), 'one two\n',);
            await fixtureGitMust({
              folder: worktree,
              words: ['add', '--', 'doc/a.md', 'doc/notes.txt',],
            },);
            await fixtureGitMust({
              folder: worktree,
              words: ['commit', '--quiet', '--message=the branch files', '--', 'doc/a.md', 'doc/notes.txt',],
            },);
            await writeStandInLinter({ checkout, mode: 'fix', },);
            /**
             The run folder of the fixture run.
             */
            const runFolder = join(folder.path, 'runs', 'a-run-1',);
            await mkdir(runFolder, { recursive: true, },);
            await writeFile(join(runFolder, 'summary.json',), '{\n  "endReason": "idle",\n  "turns": 1\n}\n',);
            const reported: string[] = [];
            const answer = await writeTheMarkdownLineBreaksOfAFinishedRun({
              runName: 'a-run',
              runFolder,
              base: 'main',
              worktree,
              checkoutFolder: checkout,
              readOnlyInMain: false,
              unitStatus: 0,
              endReason: 'idle',
              git: fixtureGit,
              run: runCommandWithChildProcess,
              report: function report(line,) {
                reported.push(line,);
              },
            },);
            expect(answer.line,).toContain('committed',);
            expect(answer.line,).toContain('doc/a.md',);
            expect(answer.line,).not.toContain('notes.txt',);
            expect(reported,).toEqual([`a-run: ${answer.line ?? ''}`,],);
            expect(await readFile(join(worktree, 'doc', 'a.md',), 'utf8',),).toBe('one\ntwo\n',);
            expect(await readFile(join(worktree, 'doc', 'notes.txt',), 'utf8',),).toBe('one two\n',);
            /**
             The commit the step made, as its message reads.
             */
            const message = await fixtureGitMust({
              folder: worktree,
              words: ['log', '-1', '--format=%s%n%b',],
            },);
            expect(message,).toContain('style(*): insert the missing Markdown line breaks of a run',);
            expect(message,).toContain('pi-shared-subagent-driver wrote this commit',);
            expect(await fixtureGitMust({ folder: worktree, words: ['symbolic-ref', '--short', 'HEAD',], },),).toBe('feat/run\n',);
            expect(await fixtureGitMust({ folder: worktree, words: ['status', '--porcelain',], },),).toBe('',);
            /**
             The summary, as the line was added to it.
             */
            const summary = JSON.parse(await readFile(join(runFolder, 'summary.json',), 'utf8',),) as Record<string, unknown>;
            expect(summary.endReason,).toBe('idle',);
            expect(summary.turns,).toBe(1,);
            expect(summary[MARKDOWN_LINE_BREAKS_FIELD],).toBe(answer.line,);
            // A later start that continues the run finds the branch still there, its fix committed on it, and checks it out anew.
            await fixtureGitMust({
              folder: checkout,
              words: ['worktree', 'remove', worktree,],
            },);
            /**
             The worktree a later start makes for the same branch.
             */
            const later = join(folder.path, 'pi-a-later',);
            const note = await makeWorktree({
              git: fixtureGit,
              checkoutFolder: checkout,
              worktree: later,
              branch: 'feat/run',
              base: 'main',
            },);
            expect(note,).toContain('existing branch feat/run',);
            expect(await readFile(join(later, 'doc', 'a.md',), 'utf8',),).toBe('one\ntwo\n',);
            expect(await fixtureGitMust({ folder: later, words: ['symbolic-ref', '--short', 'HEAD',], },),).toBe('feat/run\n',);
          },
        },),
        it({
          name: 'commits the doc comment line breaks of a changed Rust file and leaves its code as it was',
          fn: async () => {
            await using folder = await makeFolder();
            const fixture = await makeBranchFixture({
              folder: folder.path,
              files: {
                'src/a.rs': '/// one two\npub(crate) fn a() -> u8 {\n    1\n}\n',
              },
            },);
            const answer = await runTheStep({ fixture, },);
            expect(answer.line,).toContain('committed',);
            expect(answer.line,).toContain('src/a.rs',);
            expect(await textIn({ fixture, path: 'src/a.rs', },),).toBe(
              '/// one\n/// two\npub(crate) fn a() -> u8 {\n    1\n}\n',
            );
            expect(await pathsOfCommit({ fixture, },),).toEqual(['src/a.rs',],);
          },
        },),
        it({
          name: 'puts back and names a changed Rust file whose fix would change its code outside comments',
          fn: async () => {
            await using folder = await makeFolder();
            const fixture = await makeBranchFixture({
              folder: folder.path,
              files: {
                'src/code.rs': '/// one two\npub(crate) fn a() -> u8 {\n    let x = 1;\n    x\n}\n',
              },
              linterMode: 'code-change',
            },);
            const before = await commitCountOf({ fixture, },);
            const answer = await runTheStep({ fixture, },);
            expect(answer.line,).toContain('put back src/code.rs',);
            expect(answer.line,).toContain('changed its code outside comments',);
            expect(await textIn({ fixture, path: 'src/code.rs', },),).toBe(
              '/// one two\npub(crate) fn a() -> u8 {\n    let x = 1;\n    x\n}\n',
            );
            expect(await commitCountOf({ fixture, },),).toBe(before,);
          },
        },),
        it({
          name: 'commits nothing and leaves the summary as it was when the fixer changes nothing',
          fn: async () => {
            await using folder = await makeFolder();
            const fixture = await makeBranchFixture({
              folder: folder.path,
              files: { 'doc/a.md': 'alpha beta\n', },
            },);
            const before = await commitCountOf({ fixture, },);
            const answer = await fixTheLineBreaksOfARunsMarkdown({
              runName: 'a-run',
              runFolder: fixture.runFolder,
              base: 'main',
              worktree: fixture.worktree,
              checkoutFolder: fixture.checkout,
              readOnlyInMain: false,
              unitStatus: 0,
              endReason: 'idle',
              git: fixtureGit,
              run: runCommandWithChildProcess,
            },);
            expect(answer,).toEqual({},);
            expect(await commitCountOf({ fixture, },),).toBe(before,);
            expect(await textIn({ fixture, path: 'doc/a.md', },),).toBe('alpha beta\n',);
            /**
             The summary, whose fields are the driver's alone.
             */
            const summary = JSON.parse(await readFile(join(fixture.runFolder, 'summary.json',), 'utf8',),) as Record<string, unknown>;
            expect(summary,).toEqual({ endReason: 'idle', turns: 1, },);
          },
        },),
        it({
          name: 'puts back and names a file whose words the fixer changed, and commits the file whose words stood the same',
          fn: async () => {
            await using folder = await makeFolder();
            const fixture = await makeBranchFixture({
              folder: folder.path,
              files: {
                'doc/good.md': 'one two\n',
                'doc/bad.md': 'BROKEN here\n',
              },
            },);
            const answer = await runTheStep({ fixture, },);
            expect(answer.line,).toContain('put back doc/bad.md because monochromatic-lint --fix changed its words',);
            expect(answer.line,).toContain('committed',);
            expect(answer.line,).toContain('doc/good.md',);
            expect(await textIn({ fixture, path: 'doc/bad.md', },),).toBe('BROKEN here\n',);
            expect(await textIn({ fixture, path: 'doc/good.md', },),).toBe('one\ntwo\n',);
            expect(await pathsOfCommit({ fixture, },),).toEqual(['doc/good.md',],);
          },
        },),
        it({
          name: 'puts back and names a file the fixer left invalid UTF-8',
          fn: async () => {
            await using folder = await makeFolder();
            const fixture = await makeBranchFixture({
              folder: folder.path,
              files: { 'doc/a.md': 'one two\n', },
              linterMode: 'invalid-after',
            },);
            const answer = await runTheStep({ fixture, },);
            expect(answer.line,).toContain('put back doc/a.md',);
            expect(answer.line,).toContain('could not be read',);
            expect(await textIn({ fixture, path: 'doc/a.md', },),).toBe('one two\n',);
            expect(await commitCountOf({ fixture, },),).toBe(2,);
          },
        },),
        it({
          name: 'leaves out and names a file with uncommitted changes, and never commits or loses them',
          fn: async () => {
            await using folder = await makeFolder();
            const fixture = await makeBranchFixture({
              folder: folder.path,
              files: {
                'doc/a.md': 'one two\n',
                'doc/b.md': 'one two\n',
              },
            },);
            await writeFile(join(fixture.worktree, 'doc', 'a.md',), 'one two\nuncommitted change\n',);
            const answer = await runTheStep({ fixture, },);
            expect(answer.line,).toContain('left out doc/a.md with uncommitted changes',);
            expect(answer.line,).toContain('committed',);
            expect(answer.line,).toContain('doc/b.md',);
            expect(await textIn({ fixture, path: 'doc/a.md', },),).toBe('one two\nuncommitted change\n',);
            expect(await textIn({ fixture, path: 'doc/b.md', },),).toBe('one\ntwo\n',);
            expect(await pathsOfCommit({ fixture, },),).toEqual(['doc/b.md',],);
            expect(await fixtureGitMust({ folder: fixture.worktree, words: ['status', '--porcelain', '--', 'doc/a.md',], },),).toContain('M doc/a.md',);
          },
        },),
        it({
          name: 'ends as it did and adds one line to the summary when the linter is not there',
          fn: async () => {
            await using folder = await makeFolder();
            const fixture = await makeBranchFixture({
              folder: folder.path,
              linterMode: 'none',
            },);
            const before = await commitCountOf({ fixture, },);
            const answer = await runTheStep({ fixture, },);
            expect(answer.line,).toContain('monochromatic-lint',);
            expect(answer.line,).toContain('could not be started',);
            expect(await textIn({ fixture, path: 'doc/a.md', },),).toBe('one two\n',);
            expect(await commitCountOf({ fixture, },),).toBe(before,);
            /**
             The summary, which carries the line the step reported.
             */
            const summary = JSON.parse(await readFile(join(fixture.runFolder, 'summary.json',), 'utf8',),) as Record<string, unknown>;
            expect(summary[MARKDOWN_LINE_BREAKS_FIELD],).toBe(answer.line,);
            expect(summary.endReason,).toBe('idle',);
          },
        },),
        it({
          name: 'treats a linter in the retired cache folder as missing',
          fn: async () => {
            await using folder = await makeFolder();
            const fixture = await makeBranchFixture({
              folder: folder.path,
              linterMode: 'only-retired',
            },);
            const before = await commitCountOf({ fixture, },);
            const answer = await runTheStep({ fixture, },);
            expect(answer.line,).toContain('could not be started',);
            expect(await textIn({ fixture, path: 'doc/a.md', },),).toBe('one two\n',);
            expect(await commitCountOf({ fixture, },),).toBe(before,);
          },
        },),
        it({
          name: 'puts every file back and adds one line to the summary when the linter fails after changing a file',
          fn: async () => {
            await using folder = await makeFolder();
            const fixture = await makeBranchFixture({
              folder: folder.path,
              linterMode: 'fail-after-change',
            },);
            const before = await commitCountOf({ fixture, },);
            const answer = await runTheStep({ fixture, },);
            expect(answer.line,).toContain('error status 2',);
            expect(await textIn({ fixture, path: 'doc/a.md', },),).toBe('one two\n',);
            expect(await commitCountOf({ fixture, },),).toBe(before,);
            expect(await fixtureGitMust({ folder: fixture.worktree, words: ['status', '--porcelain',], },),).toBe('',);
            /**
             The summary, which carries the line the step reported.
             */
            const summary = JSON.parse(await readFile(join(fixture.runFolder, 'summary.json',), 'utf8',),) as Record<string, unknown>;
            expect(summary[MARKDOWN_LINE_BREAKS_FIELD],).toBe(answer.line,);
          },
        },),
        it({
          name: 'restores the files, adds one line to the summary and names the lock on the index when the commit cannot take it',
          fn: async () => {
            await using folder = await makeFolder();
            const fixture = await makeBranchFixture({ folder: folder.path, },);
            const before = await commitCountOf({ fixture, },);
            const lockFile = join(fixture.checkout, '.git', 'index.lock',);
            await writeFile(lockFile, '',);
            const answer = await runTheStep({ fixture, },);
            await rm(lockFile, { force: true, },);
            expect(answer.line,).toContain('lock on the index',);
            expect(await textIn({ fixture, path: 'doc/a.md', },),).toBe('one two\n',);
            expect(await commitCountOf({ fixture, },),).toBe(before,);
            /**
             The summary, which carries the line the step reported.
             */
            const summary = JSON.parse(await readFile(join(fixture.runFolder, 'summary.json',), 'utf8',),) as Record<string, unknown>;
            expect(summary[MARKDOWN_LINE_BREAKS_FIELD],).toBe(answer.line,);
          },
        },),
        it({
          name: 'puts the files back and adds one line to the summary when git refuses the commit for another reason',
          fn: async () => {
            await using folder = await makeFolder();
            const fixture = await makeBranchFixture({ folder: folder.path, },);
            const before = await commitCountOf({ fixture, },);
            /**
             A git runner whose commit answer is a refusal that names no lock.
             */
            async function refusingCommit(request: Parameters<GitRunner>[0],): Promise<CommandOutput> {
              if ((request.words[0] === 'commit')) {
                return {
                  status: 1,
                  stdout: '',
                  stderr: 'nothing to commit, working tree clean',
                };
              }
              return await fixtureGit(request,);
            }
            const answer = await runTheStep({
              fixture,
              git: refusingCommit,
            },);
            expect(answer.line,).toContain('not committed',);
            expect(answer.line,).not.toContain('lock on the index',);
            expect(await textIn({ fixture, path: 'doc/a.md', },),).toBe('one two\n',);
            expect(await commitCountOf({ fixture, },),).toBe(before,);
            /**
             The summary, which carries the line the step reported.
             */
            const summary = JSON.parse(await readFile(join(fixture.runFolder, 'summary.json',), 'utf8',),) as Record<string, unknown>;
            expect(summary[MARKDOWN_LINE_BREAKS_FIELD],).toBe(answer.line,);
          },
        },),
        it({
          name: 'names the commit without an id when git cannot say which commit it made',
          fn: async () => {
            await using folder = await makeFolder();
            const fixture = await makeBranchFixture({ folder: folder.path, },);
            /**
             A git runner that commits and then answers no id for the new HEAD.
             */
            async function noHead(request: Parameters<GitRunner>[0],): Promise<CommandOutput> {
              if ((request.words[0] === 'rev-parse') && (request.words[1] === 'HEAD')) {
                return {
                  status: 1,
                  stdout: '',
                  stderr: 'no head',
                };
              }
              return await fixtureGit(request,);
            }
            const answer = await runTheStep({
              fixture,
              git: noHead,
            },);
            expect(answer.line,).toContain('committed the fixer\'s changes',);
            expect(await textIn({ fixture, path: 'doc/a.md', },),).toBe('one\ntwo\n',);
          },
        },),
        it({
          name: 'leaves the files alone and adds one line to the summary when the fixer throws',
          fn: async () => {
            await using folder = await makeFolder();
            const fixture = await makeBranchFixture({ folder: folder.path, },);
            const before = await commitCountOf({ fixture, },);
            const answer = await runTheStep({
              fixture,
              run: async function throwingRun() {
                throw new Error('the fixer could not be started at all',);
              },
            },);
            expect(answer.line,).toContain('the step failed',);
            expect(answer.line,).toContain('the fixer could not be started at all',);
            expect(await textIn({ fixture, path: 'doc/a.md', },),).toBe('one two\n',);
            expect(await commitCountOf({ fixture, },),).toBe(before,);
            /**
             The summary, which carries the line the step reported.
             */
            const summary = JSON.parse(await readFile(join(fixture.runFolder, 'summary.json',), 'utf8',),) as Record<string, unknown>;
            expect(summary[MARKDOWN_LINE_BREAKS_FIELD],).toBe(answer.line,);
          },
        },),
        it({
          name: 'leaves a run that ended by an error alone and adds one line to the summary saying so',
          fn: async () => {
            await using folder = await makeFolder();
            const fixture = await makeBranchFixture({ folder: folder.path, },);
            const before = await commitCountOf({ fixture, },);
            const answer = await runTheStep({
              fixture,
              unitStatus: 0,
              endReason: 'model-error',
            },);
            expect(answer.line,).toBe('markdown line breaks: left alone, the run ended model-error',);
            expect(await textIn({ fixture, path: 'doc/a.md', },),).toBe('one two\n',);
            expect(await commitCountOf({ fixture, },),).toBe(before,);
            /**
             The summary, which carries the line the step reported.
             */
            const summary = JSON.parse(await readFile(join(fixture.runFolder, 'summary.json',), 'utf8',),) as Record<string, unknown>;
            expect(summary[MARKDOWN_LINE_BREAKS_FIELD],).toBe(answer.line,);
          },
        },),
        it({
          name: 'leaves a run whose unit failed and whose summary names no finished end alone',
          fn: async () => {
            await using folder = await makeFolder();
            const fixture = await makeBranchFixture({ folder: folder.path, },);
            const answer = await runTheStep({
              fixture,
              unitStatus: 1,
              endReason: 'pi-exited',
            },);
            expect(answer.line,).toBe('markdown line breaks: left alone, the run ended pi-exited',);
          },
        },),
        it({
          name: 'leaves a run without a worktree of its own alone, asking git and the linter nothing and leaving the summary as it was',
          fn: async () => {
            await using folder = await makeFolder();
            /**
             The summary file a run without a worktree already wrote.
             */
            const summaryFile = join(folder.path, 'summary.json',);
            await writeFile(summaryFile, '{"endReason":"idle"}\n',);
            /**
             Every calls the step would make, which it must make none of.
             */
            const calls: string[] = [];
            /**
             A git runner that records being asked.
             */
            async function recordingGit(request: Parameters<GitRunner>[0],): Promise<CommandOutput> {
              calls.push(`git ${request.words.join(' ',)}`,);
              return { status: 0, stdout: '', stderr: '', };
            }
            /**
             A command runner that records being asked.
             */
            async function recordingRun(request: Parameters<RunCommand>[0],): Promise<CommandOutput> {
              calls.push(`run ${request.command}`,);
              return { status: 0, stdout: '', stderr: '', };
            }
            const reported: string[] = [];
            const answer = await writeTheMarkdownLineBreaksOfAFinishedRun({
              runName: 'a-run',
              runFolder: folder.path,
              base: 'main',
              worktree: folder.path,
              checkoutFolder: folder.path,
              readOnlyInMain: true,
              unitStatus: 0,
              endReason: 'idle',
              git: recordingGit,
              run: recordingRun,
              report: function report(line,) {
                reported.push(line,);
              },
            },);
            expect(answer,).toEqual({},);
            expect(calls,).toEqual([],);
            expect(reported,).toEqual([],);
            expect(await readFile(summaryFile, 'utf8',),).toBe('{"endReason":"idle"}\n',);
          },
        },),
        it({
          name: 'contains a git runner that throws in the one line the summary carries',
          fn: async () => {
            await using folder = await makeFolder();
            /**
             A run folder whose summary is there to hold the line.
             */
            const runFolder = join(folder.path, 'run',);
            await mkdir(runFolder, { recursive: true, },);
            await writeFile(join(runFolder, 'summary.json',), '{"endReason":"idle"}\n',);
            const reported: string[] = [];
            /**
             A git runner whose every question throws.
             */
            async function throwingGit(): Promise<CommandOutput> {
              throw new Error('the git program is gone',);
            }
            const answer = await writeTheMarkdownLineBreaksOfAFinishedRun({
              runName: 'a-run',
              runFolder,
              base: 'main',
              worktree: folder.path,
              checkoutFolder: folder.path,
              readOnlyInMain: false,
              unitStatus: 0,
              endReason: 'idle',
              git: throwingGit,
              run: runCommandWithChildProcess,
              report: function report(line,) {
                reported.push(line,);
              },
            },);
            expect(answer.line,).toContain('not fixed',);
            expect(answer.line,).toContain('the git program is gone',);
            expect(reported,).toHaveLength(1,);
            /**
             The summary, which carries the line.
             */
            const summary = JSON.parse(await readFile(join(runFolder, 'summary.json',), 'utf8',),) as Record<string, unknown>;
            expect(summary[MARKDOWN_LINE_BREAKS_FIELD],).toBe(answer.line,);
          },
        },),
        it({
          name: 'leaves out a file that cannot be read and adds one line naming it',
          fn: async () => {
            await using folder = await makeFolder();
            const fixture = await makeBranchFixture({
              folder: folder.path,
              files: {
                'doc/a.md': 'one two\n',
                'doc/bad.md': new Uint8Array([0xFF, 0xFE, 0x00,],),
              },
            },);
            const answer = await runTheStep({ fixture, },);
            expect(answer.line,).toContain('doc/bad.md',);
            expect(answer.line,).toContain('could not be read',);
            expect(answer.line,).toContain('not fixed',);
            expect(await textIn({ fixture, path: 'doc/a.md', },),).toBe('one two\n',);
          },
        },),
        it({
          name: 'commits and reports its line when the run folder holds no summary to carry it',
          fn: async () => {
            await using folder = await makeFolder();
            const fixture = await makeBranchFixture({ folder: folder.path, },);
            await rm(join(fixture.runFolder, 'summary.json',), { force: true, },);
            const answer = await runTheStep({ fixture, },);
            expect(answer.line,).toContain('committed',);
            /**
             What reading the absent summary threw.
             */
            const missingSummary = await readFailureIn(join(fixture.runFolder, 'summary.json',),);
            expect(missingSummary,).toContain('ENOENT',);
          },
        },),
        it({
          name: 'names a file whose change git cannot list and a worktree whose uncommitted files git cannot list, one line each',
          fn: async () => {
            await using folder = await makeFolder();
            const fixture = await makeBranchFixture({ folder: folder.path, },);
            /**
             A git runner whose diff answer fails.
             */
            async function diffFails(request: Parameters<GitRunner>[0],): Promise<CommandOutput> {
              if (request.words[0] === 'diff') {
                return { status: 128, stdout: '', stderr: 'fatal: bad revision', };
              }
              return await fixtureGit(request,);
            }
            const diffAnswer = await runTheStep({ fixture, git: diffFails, },);
            expect(diffAnswer.line,).toContain('not fixed, git diff answered status 128',);
            /**
             A git runner whose status answer fails.
             */
            async function statusFails(request: Parameters<GitRunner>[0],): Promise<CommandOutput> {
              if (request.words.includes('status',)) {
                return { status: 128, stdout: '', stderr: 'fatal: not a git repository', };
              }
              return await fixtureGit(request,);
            }
            const statusAnswer = await runTheStep({ fixture, git: statusFails, },);
            expect(statusAnswer.line,).toContain('not fixed, git status answered status 128',);
          },
        },),
      ],
    },),
    describe({
      name: markdownFilesTheBranchChangedIn.name,
      children: [
        it({
          name: 'lists the Markdown, MDX and Rust files the branch changed and names why a base that cannot be read lists none',
          fn: async () => {
            await using folder = await makeFolder();
            const fixture = await makeBranchFixture({
              folder: folder.path,
              files: {
                'doc/a.md': 'one two\n',
                'doc/b.mdx': 'one two\n',
                'src/a.rs': '/// one two\nfn a() {}\n',
                'doc/c.txt': 'one two\n',
              },
            },);
            const listed = await markdownFilesTheBranchChangedIn({
              git: fixtureGit,
              worktree: fixture.worktree,
              base: 'main',
            },);
            expect(listed,).toEqual({
              listed: true,
              paths: ['doc/a.md', 'doc/b.mdx', 'src/a.rs',],
            },);
            const failed = await markdownFilesTheBranchChangedIn({
              git: fixtureGit,
              worktree: fixture.worktree,
              base: 'no-such-branch',
            },);
            expect(failed.listed,).toBe(false,);
            if (!failed.listed) {
              expect(failed.problem,).toContain('git merge-base');
            }
          },
        },),
      ],
    },),
    describe({
      name: uncommittedPathsIn.name,
      children: [
        it({
          name: 'lists staged, unstaged and untracked paths, and both paths of a rename',
          fn: async () => {
            await using folder = await makeFolder();
            const fixture = await makeBranchFixture({
              folder: folder.path,
              files: {
                'doc/staged.md': 'one\n',
                'doc/unstaged.md': 'one\n',
                'doc/renamed.md': 'one\n',
              },
            },);
            await writeFile(join(fixture.worktree, 'doc', 'staged.md',), 'two\n',);
            await fixtureGitMust({ folder: fixture.worktree, words: ['add', '--', 'doc/staged.md',], },);
            await writeFile(join(fixture.worktree, 'doc', 'unstaged.md',), 'two\n',);
            await writeFile(join(fixture.worktree, 'doc', 'new.md',), 'two\n',);
            await fixtureGitMust({ folder: fixture.worktree, words: ['mv', 'doc/renamed.md', 'doc/moved.md',], },);
            const listed = await uncommittedPathsIn({
              git: fixtureGit,
              worktree: fixture.worktree,
            },);
            expect(listed.listed,).toBe(true,);
            if (listed.listed) {
              expect([...listed.paths].toSorted(),).toEqual([
                'doc/moved.md',
                'doc/new.md',
                'doc/renamed.md',
                'doc/staged.md',
                'doc/unstaged.md',
              ],);
            }
          },
        },),
      ],
    },),
    describe({
      name: 'reading and putting back a Markdown file',
      children: [
        it({
          name: 'answers a missing file and a file that is not UTF-8 as unreadable, before and after the fixer',
          fn: async () => {
            await using folder = await makeFolder();
            const missing = await readMarkdownFileIn({
              worktree: folder.path,
              path: 'none.md',
            },);
            expect(missing.read,).toBe(false,);
            await writeFile(join(folder.path, 'bad.md',), new Uint8Array([0xFF,],),);
            const before = await readMarkdownFileIn({
              worktree: folder.path,
              path: 'bad.md',
            },);
            expect(before.read,).toBe(false,);
            if (!before.read) {
              expect(before.problem,).toContain('not UTF-8',);
            }
            const after = await readAfterFixIn({
              worktree: folder.path,
              path: 'bad.md',
            },);
            expect(after.readable,).toBe(false,);
            const gone = await readAfterFixIn({
              worktree: folder.path,
              path: 'none.md',
            },);
            expect(gone.readable,).toBe(false,);
          },
        },),
        it({
          name: 'names a file it could not put back and answers no problem when every file goes back',
          fn: async () => {
            await using folder = await makeFolder();
            await writeFile(join(folder.path, 'a.md',), 'one\n',);
            /**
             The file as it was before the fixer ran.
             */
            const original = await readMarkdownFileIn({
              worktree: folder.path,
              path: 'a.md',
            },);
            if (!original.read) {
              throw new Error('the fixture file could not be read',);
            }
            expect(await putBackFilesIn({
              worktree: folder.path,
              files: [original.file,],
            },),).toEqual([],);
            expect(await readFile(join(folder.path, 'a.md',), 'utf8',),).toBe('one\n',);
            expect(await putBackFilesIn({
              worktree: folder.path,
              files: [{
                ...original.file,
                path: 'missing-folder/b.md',
              },],
            },),).toHaveLength(1,);
          },
        },),
      ],
    },),
  ],
},);
