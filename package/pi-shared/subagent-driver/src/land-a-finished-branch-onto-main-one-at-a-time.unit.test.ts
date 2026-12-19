/**
 The landing command against throwaway repositories of its own: a clean merge that prints `LANDED`, a conflict that prints
 `NOT merged: conflicts` and leaves `main` untouched, a red check that prints `RED` and settles no issue, and a held lock that
 keeps a commit on main waiting until the landing ends.

 Each test has a home, a Git repository, a runs folder, a state folder and stand-ins for `task-run`, `mise` and `gh` of its own.
 The real Git creates the branches, the merge and the worktree; no test reads or changes this repository's main checkout or
 touches any issue on GitHub.
 */

import { spawn, } from 'node:child_process';
import {
  chmod,
  mkdir,
  mkdtemp,
  readFile,
  rm,
  stat,
  writeFile,
} from 'node:fs/promises';
import {
  delimiter,
  dirname,
  join,
} from 'node:path';
import { setTimeout as wait, } from 'node:timers/promises';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { fixtureGit, } from './git-of-a-throwaway-repository-fixture.ts';

/**
 The command's source entry, which the task runs, so the test exercises the same file.
 */
const LANDING_COMMAND = new URL('land-a-finished-branch-onto-main-one-at-a-time.ts', import.meta.url,).pathname;

/**
 How long one command of this file may take.
 */
const COMMAND_MILLISECONDS = 120_000;

/**
 How long a test waits for a stand-in check to start.
 */
const STARTED_MILLISECONDS = 30_000;

/**
 How long the test waits before it decides a held lock kept the second command waiting.
 */
const LOCK_HOLD_MILLISECONDS = 1_000;

/**
 How long the test waits between two looks for a file a stand-in writes.
 */
const LOOK_MILLISECONDS = 50;

/**
 A throwaway repository and the folders a landing of it uses.
 */
type Fixture = {
  readonly path: string;
  readonly home: string;
  readonly repo: string;
  readonly runs: string;
  readonly state: string;
  readonly bins: string;
  readonly log: string;
  readonly runtime: string;
  readonly temporary: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Writes one stand-in program.

 @param request - where it goes, its name and its body after the shell line

 @example
 ```ts
 await writeProgram({ folder: '/t/bin', name: 'mise', body: 'exit 0', });
 ```
 */
async function writeProgram({
  folder,
  name,
  body,
}: {
  readonly folder: string;
  readonly name: string;
  readonly body: string;
}): Promise<void> {
  /**
   The program's file.
   */
  const file = join(
    folder,
    name,
  );
  await writeFile(
    file,
    `#!/usr/bin/env bash\n${body}\n`,
  );
  await chmod(
    file,
    0o700,
  );
}

/**
 Says whether a path is there.

 @param path - the path to look for

 @returns whether the path exists

 @example
 ```ts
 const there = await pathExists('/repo/a-file.txt',);
 ```
 */
async function pathExists(path: string,): Promise<boolean> {
  try {
    await stat(path,);
    return true;
  }
  catch (_error: unknown) {
    return false;
  }
}

/**
 Makes one fixture folder with its stand-ins, its runs folder, its state folder and an initialized repository.

 @returns the fixture and its disposer

 @example
 ```ts
 await using fixture = await makeFixture();
 ```
 */
async function makeFixture(): Promise<Fixture> {
  /**
   The folder every other folder lies under.
   */
  const path = await mkdtemp(join(
    scratchRoot(),
    'pi-landing-command-',
  ),);
  /**
   The home of the test's own.
   */
  const home = join(
    path,
    'home',
  );
  /**
   The repository's main checkout.
   */
  const repo = join(
    path,
    'repo',
  );
  /**
   The folder of Pi runs.
   */
  const runs = join(
    path,
    'runs',
  );
  /**
   The state folder holding the session's files and check logs.
   */
  const state = join(
    path,
    'state',
  );
  /**
   The folder of stand-in programs.
   */
  const bins = join(
    path,
    'bin',
  );
  /**
   The file where the stand-ins log the words they were given.
   */
  const log = join(
    path,
    'stand-ins.log',
  );
  /**
   The test's runtime folder.
   */
  const runtime = join(
    home,
    'runtime',
  );
  /**
   The test's temporary folder.
   */
  const temporary = join(
    home,
    'tmp',
  );
  await Promise.all([
    home,
    repo,
    runs,
    state,
    bins,
    runtime,
    temporary,
    join(
      repo,
      '.claude',
      'worktrees',
    ),
  ].map(async function make(folder,) {
    await mkdir(
      folder,
      { recursive: true, },
    );
  },));
  await writeFile(
    log,
    '',
  );
  await writeProgram({
    folder: bins,
    name: 'task-run',
    body: [
      String.raw`printf 'task-run %s\n' "$*" >> "$STAND_IN_LOG"`,
      'if [ -n "$STAND_IN_FAIL_WHEN_FILE_IS_HERE" ] && [ -e "$STAND_IN_FAIL_WHEN_FILE_IS_HERE" ]; then',
      String.raw`  printf 'Error: %s is in the checked folder\n' "$STAND_IN_FAIL_WHEN_FILE_IS_HERE" >&2; exit 1`,
      'fi',
      'if [ -n "$STAND_IN_FAIL_CHECK" ]; then',
      String.raw`  case "$*" in *"$STAND_IN_FAIL_CHECK"*) printf 'Error: boom\n' >&2; exit 1 ;; esac`,
      'fi',
      'if [ -n "$STAND_IN_WAIT_FOR" ] && [ "$1" = "$STAND_IN_WAIT_FOR" ]; then',
      '  : > "$STAND_IN_STARTED"',
      '  while [ ! -e "$STAND_IN_RELEASE" ]; do sleep 0.1; done',
      'fi',
      'exit 0',
    ].join('\n',),
  },);
  await writeProgram({
    folder: bins,
    name: 'mise',
    body: [
      String.raw`printf 'mise %s\n' "$*" >> "$STAND_IN_LOG"`,
      'if [ -n "$STAND_IN_FAIL_WHEN_FILE_IS_HERE" ] && [ -e "$STAND_IN_FAIL_WHEN_FILE_IS_HERE" ]; then',
      String.raw`  printf 'Error: %s is in the checked folder\n' "$STAND_IN_FAIL_WHEN_FILE_IS_HERE" >&2; exit 1`,
      'fi',
      'exit 0',
    ].join('\n',),
  },);
  await writeProgram({
    folder: bins,
    name: 'gh',
    body: 'printf \'gh %s\\n\' "$*" >> "$STAND_IN_LOG"\nexit 0',
  },);
  await fixtureGit({
    words: ['init', '-q', '-b', 'main',],
    folder: repo,
    environment: {
      HOME: home,
      XDG_RUNTIME_DIR: runtime,
    },
  },);
  await fixtureGit({
    words: ['config', 'user.name', 'A Tester',],
    folder: repo,
    environment: {
      HOME: home,
      XDG_RUNTIME_DIR: runtime,
    },
  },);
  await fixtureGit({
    words: ['config', 'user.email', 'tester@example.invalid',],
    folder: repo,
    environment: {
      HOME: home,
      XDG_RUNTIME_DIR: runtime,
    },
  },);
  await writeFile(
    join(
      repo,
      'a-file.txt',
    ),
    'base\n',
  );
  await fixtureGit({
    words: ['add', '--', 'a-file.txt',],
    folder: repo,
    environment: {
      HOME: home,
      XDG_RUNTIME_DIR: runtime,
    },
  },);
  await fixtureGit({
    words: ['commit', '-q', '-m', 'base',],
    folder: repo,
    environment: {
      HOME: home,
      XDG_RUNTIME_DIR: runtime,
    },
  },);
  return {
    path,
    home,
    repo,
    runs,
    state,
    bins,
    log,
    runtime,
    temporary,
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(
        path,
        {
          recursive: true,
          force: true,
        },
      );
    },
  };
}

/**
 The environment one child of a fixture gets.

 @param request - the fixture and any variables the test adds

 @returns the child's environment

 @example
 ```ts
 const env = environmentOf({ fixture, extra: {}, },);
 ```
 */
function environmentOf({
  fixture,
  extra,
}: {
  readonly fixture: Fixture;
  readonly extra: Readonly<Record<string, string>>;
},): NodeJS.ProcessEnv {
  return {
    PATH: [
      fixture.bins,
      dirname(process.execPath,),
      '/usr/bin',
      '/bin',
    ].join(delimiter,),
    HOME: fixture.home,
    TMPDIR: fixture.temporary,
    XDG_RUNTIME_DIR: fixture.runtime,
    DBUS_SESSION_BUS_ADDRESS: '',
    GIT_CONFIG_NOSYSTEM: '1',
    GIT_CONFIG_GLOBAL: '/dev/null',
    GIT_ASKPASS: '',
    GIT_TERMINAL_PROMPT: '0',
    LANG: 'C',
    STAND_IN_LOG: fixture.log,
    ...extra,
  };
}

/**
 Runs Git in the fixture as the fixture's own user.

 @param request - the fixture, the words and the worktree folder

 @returns what Git answered

 @example
 ```ts
 const made = await gitIn({ fixture, words: ['status', '--short',], folder: fixture.repo, });
 ```
 */
async function gitIn({
  fixture,
  words,
  folder,
}: {
  readonly fixture: Fixture;
  readonly words: readonly string[];
  readonly folder: string;
},): Promise<Awaited<ReturnType<typeof fixtureGit>>> {
  return await fixtureGit({
    words,
    folder,
    environment: {
      HOME: fixture.home,
      XDG_RUNTIME_DIR: fixture.runtime,
    },
  },);
}

/**
 Creates a branch in a worktree of the repository, with one commit adding or changing one file.

 @param request - the fixture, the branch's name, the file and its text

 @returns the worktree's folder

 @example
 ```ts
 const worktree = await addBranch({ fixture, branch: 'feat/x', file: 'feature.txt', text: 'one\n', });
 ```
 */
async function addBranch({
  fixture,
  branch,
  file,
  text,
}: {
  readonly fixture: Fixture;
  readonly branch: string;
  readonly file: string;
  readonly text: string;
},): Promise<string> {
  /**
   The worktree the branch is checked out in.
   */
  const worktree = join(
    fixture.repo,
    '.claude',
    'worktrees',
    `pi-${branch.split('/',)[1] ?? branch}`,
  );
  await gitIn({
    fixture,
    words: ['worktree', 'add', '-q', '-b', branch, worktree, 'main',],
    folder: fixture.repo,
  },);
  await writeFile(
    join(
      worktree,
      file,
    ),
    text,
  );
  await gitIn({
    fixture,
    words: ['add', '--', file,],
    folder: worktree,
  },);
  await gitIn({
    fixture,
    words: ['commit', '-q', '-m', `work on ${branch}`,],
    folder: worktree,
  },);
  return worktree;
}

/**
 Runs the landing command as a child of the test and collects its streams.

 @param request - the fixture, the command's words, its standard input and extra environment

 @returns the status and both streams

 @example
 ```ts
 const ran = await runLanding({ fixture, args: [], input: '{}', extra: {}, },);
 ```
 */
async function runLanding({
  fixture,
  args = [],
  input,
  extra = {},
}: {
  readonly fixture: Fixture;
  readonly args?: readonly string[];
  readonly input?: string;
  readonly extra?: Readonly<Record<string, string>>;
},): Promise<{
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
}> {
  return await new Promise(function run(resolve, reject,) {
    /**
     The child command.
     */
    const child = spawn(
      process.execPath,
      [
        LANDING_COMMAND,
        `--checkout-folder=${fixture.repo}`,
        `--runs-folder=${fixture.runs}`,
        `--state-folder=${fixture.state}`,
        ...args,
      ],
      {
        cwd: fixture.repo,
        env: environmentOf({
          fixture,
          extra,
        },),
        stdio: [
          'pipe',
          'pipe',
          'pipe',
        ],
      },
    );
    /**
     What standard output printed.
     */
    const stdout: string[] = [];
    /**
     What standard error printed.
     */
    const stderr: string[] = [];
    /**
     The bound that ends a child that never answers.
     */
    const timer = setTimeout(function stop() {
      child.kill('SIGKILL',);
      reject(new Error(`the landing command did not end within ${String(COMMAND_MILLISECONDS,)} ms`,),);
    }, COMMAND_MILLISECONDS,);
    child.stdout.on('data', function take(chunk: Buffer) {
      stdout.push(String(chunk,),);
    },);
    child.stderr.on('data', function take(chunk: Buffer) {
      stderr.push(String(chunk,),);
    },);
    child.on('error', function failed(error: Error) {
      clearTimeout(timer,);
      reject(error,);
    },);
    child.on('close', function ended(code,) {
      clearTimeout(timer,);
      resolve({
        status: (((typeof code) === 'number') ? code : 1),
        stdout: stdout.join('',),
        stderr: stderr.join('',),
      },);
    },);
    child.stdin.end(input ?? '',);
  },);
}

/**
 Reads what the stand-ins logged.

 @param fixture - the fixture whose log is read

 @returns the log's text

 @example
 ```ts
 const logged = await loggedBy({ fixture, });
 ```
 */
async function loggedBy({ fixture, }: { readonly fixture: Fixture },): Promise<string> {
  return await readFile(
    fixture.log,
    { encoding: 'utf8', },
  );
}

/**
 Waits, bounded, until a file a stand-in check writes is there.

 @param request - the file and how long to wait

 @example
 ```ts
 await waitForFile({ file: '/t/started', milliseconds: 1000, });
 ```
 */
async function waitForFile({
  file,
  milliseconds,
}: {
  readonly file: string;
  readonly milliseconds: number;
},): Promise<void> {
  /**
   When this wait's bound runs out.
   */
  const deadline = Date.now() + milliseconds;
  /* oxlint-disable eslint/no-await-in-loop -- this look at the file repeats after a pause until the stand-in writes it or the
     bound passes. See doc/lint/sequential-awaits.md. */
  while (!await pathExists(file,)) {
    if (Date.now() >= deadline) {
      throw new Error(`the test waited ${String(milliseconds,)} ms for ${file} and it never appeared`,);
    }
    await wait(LOOK_MILLISECONDS,);
  }
  /* oxlint-enable eslint/no-await-in-loop */
}

await describe({
  name: 'land-a-finished-branch-onto-main-one-at-a-time',
  children: [
    it({
      name: 'merges a clean branch with its subject and body, runs each check plus check:files, settles its issues and removes the worktree, printing LANDED',
      fn: async () => {
        await using fixture = await makeFixture();
        /**
         The branch's worktree.
         */
        const worktree = await addBranch({
          fixture,
          branch: 'feat/clean-merge',
          file: 'feature.txt',
          text: 'feature\n',
        },);
        /**
         The settings the landing reads from standard input.
         */
        const settings = JSON.stringify({
          find: 'clean-merge',
          subject: 'feat(example): add the clean feature',
          body: 'The body line the merge commit carries.',
          checks: ['example:test:unit',],
          close: { 101: 'Mended on main.', },
          note: { 102: 'Read on main.', },
          leave: [],
        },);
        /**
         What the command answered.
         */
        const ran = await runLanding({
          fixture,
          input: settings,
        },);
        expect(ran.status,).toBe(0,);
        expect(ran.stdout,).toContain('LANDED feat/clean-merge',);
        expect(ran.stdout,).toContain('git merge alone took ',);
        expect(ran.stdout,).toContain('worktrees standing (issue 7013)',);
        expect(ran.stdout,).toContain('close 101 exit 0',);
        expect(ran.stdout,).toContain('note 102 exit 0',);
        expect(ran.stdout,).toContain('  worktree gone',);
        /**
         The newest commit's whole message.
         */
        const message = await gitIn({
          fixture,
          words: ['log', '--max-count=1', '--format=%B',],
          folder: fixture.repo,
        },);
        expect(message.stdout,).toContain('feat(example): add the clean feature',);
        expect(message.stdout,).toContain('The body line the merge commit carries.',);
        /**
         What the stand-ins logged.
         */
        const logged = await loggedBy({ fixture, },);
        expect(logged,).toContain('task-run //package/example:test:unit',);
        expect(logged,).toContain('mise run //:check:files',);
        expect(logged,).toContain('gh issue close 101 --repo Aquaticats/Monochromatic --reason completed --comment Mended on main.',);
        expect(logged,).toContain('gh issue comment 102 --repo Aquaticats/Monochromatic --body Read on main.',);
        expect(await pathExists(worktree,),).toBe(false,);
        /**
         The session's handled file, which holds the key alone when the runs folder holds no run folder of it.
         */
        const handled = await readFile(
          join(
            fixture.state,
            'handled.txt',
          ),
          { encoding: 'utf8', },
        );
        expect(handled,).toBe('clean-merge\n',);
        /**
         Whether the lock directory was released.
         */
        const lockLeft = await pathExists(join(
          fixture.repo,
          '.git',
          'land-a-finished-branch-onto-main-one-at-a-time.lock',
        ),);
        expect(lockLeft,).toBe(false,);
      },
    },),
    it({
      name: 'names the run folder in a handled entry and reads the key of a handled entry that names one',
      fn: async () => {
        await using fixture = await makeFixture();
        await addBranch({
          fixture,
          branch: 'feat/named-run',
          file: 'feature.txt',
          text: 'feature\n',
        },);
        await mkdir(
          join(
            fixture.runs,
            'named-run-1',
          ),
          { recursive: true, },
        );
        await writeFile(
          join(
            fixture.runs,
            'named-run-1',
            'summary.json',
          ),
          '{}',
        );
        await writeFile(
          join(
            fixture.state,
            'handled.txt',
          ),
          'named-run\tnamed-run-0\n',
        );
        /**
         What the command answered with a handled entry already naming an earlier run.
         */
        const ran = await runLanding({
          fixture,
          input: JSON.stringify({
            find: 'named-run',
            subject: 'feat(example): merge the branch whose handled entry names a run',
            body: 'The handled entry names the run folder it handled.',
            checks: [],
            close: {},
            note: {},
            leave: [],
          },),
        },);
        expect(ran.status,).toBe(0,);
        expect(ran.stdout,).toContain('feat/named-run | key named-run |');
        /**
         The handled entries after the landing.
         */
        const handled = await readFile(
          join(
            fixture.state,
            'handled.txt',
          ),
          { encoding: 'utf8', },
        );
        expect(handled,).toBe('named-run\tnamed-run-0\nnamed-run\tnamed-run-1\n',);
      },
    },),
    it({
      name: 'prints NOT merged: conflicts on a conflicting branch and leaves main untouched and its worktree in place',
      fn: async () => {
        await using fixture = await makeFixture();
        /**
         The conflicting branch's worktree.
         */
        const worktree = await addBranch({
          fixture,
          branch: 'feat/conflict-branch',
          file: 'a-file.txt',
          text: 'branch change\n',
        },);
        await writeFile(
          join(
            fixture.repo,
            'a-file.txt',
          ),
          'main change\n',
        );
        await gitIn({
          fixture,
          words: ['add', '--', 'a-file.txt',],
          folder: fixture.repo,
        },);
        await gitIn({
          fixture,
          words: ['commit', '-q', '-m', 'main change',],
          folder: fixture.repo,
        },);
        /**
         What main pointed at before the landing tried.
         */
        const before = await gitIn({
          fixture,
          words: ['rev-parse', 'main',],
          folder: fixture.repo,
        },);
        /**
         What the main checkout's status says before the landing tries.
         */
        const statusBefore = await gitIn({
          fixture,
          words: ['status', '--short',],
          folder: fixture.repo,
        },);
        /**
         What the command answered.
         */
        const ran = await runLanding({
          fixture,
          input: JSON.stringify({
            find: 'conflict-branch',
            subject: 'feat(example): merge the conflicting branch',
            body: 'This merge must not happen.',
            checks: ['example:test:unit',],
            close: {},
            note: {},
            leave: [],
          },),
        },);
        expect(ran.status,).toBe(1,);
        expect(`${ran.stdout}${ran.stderr}`,).toContain('NOT merged: conflicts',);
        expect(`${ran.stdout}${ran.stderr}`,).not.toContain('LANDED',);
        /**
         What main points at after the landing tried.
         */
        const after = await gitIn({
          fixture,
          words: ['rev-parse', 'main',],
          folder: fixture.repo,
        },);
        expect(after.stdout,).toBe(before.stdout,);
        /**
         Whether an unfinished merge was left in the main checkout.
         */
        const mergeHead = await pathExists(join(
          fixture.repo,
          '.git',
          'MERGE_HEAD',
        ),);
        expect(mergeHead,).toBe(false,);
        /**
         What the main checkout's status says after the refused landing.
         */
        const statusAfter = await gitIn({
          fixture,
          words: ['status', '--short',],
          folder: fixture.repo,
        },);
        expect(statusAfter.stdout,).toBe(statusBefore.stdout,);
        expect(await pathExists(worktree,),).toBe(true,);
        expect(await loggedBy({ fixture, },),).toBe('',);
      },
    },),
    it({
      name: 'prints RED with the failing check and settles no issue when a check fails after the merge',
      fn: async () => {
        await using fixture = await makeFixture();
        await addBranch({
          fixture,
          branch: 'feat/red-check',
          file: 'feature.txt',
          text: 'feature\n',
        },);
        /**
         What the command answered with one failing check.
         */
        const ran = await runLanding({
          fixture,
          input: JSON.stringify({
            find: 'red-check',
            subject: 'feat(example): merge the red branch',
            body: 'The merge lands and its check fails.',
            checks: ['example:test:unit',],
            close: { 201: 'Should not close.', },
            note: { 202: 'Should not note.', },
            leave: [],
          },),
          extra: { STAND_IN_FAIL_CHECK: 'example:test:unit', },
        },);
        expect(ran.status,).toBe(1,);
        expect(ran.stdout,).toContain('RED, no issue touched:',);
        expect(ran.stdout,).toContain('example:test:unit',);
        expect(ran.stdout,).toContain('feat/red-check landed on main and a check after the merge is red',);
        expect(ran.stdout,).not.toContain('LANDED',);
        /**
         What the stand-ins logged.
         */
        const logged = await loggedBy({ fixture, },);
        expect(logged,).toContain('task-run //package/example:test:unit',);
        expect(logged,).toContain('mise run //:check:files',);
        expect(logged,).not.toContain('gh issue',);
      },
    },),
    it({
      name: 'keeps a worktree holding uncommitted work and reports WORKTREE KEPT, never forcing its removal',
      fn: async () => {
        await using fixture = await makeFixture();
        /**
         The branch's worktree.
         */
        const worktree = await addBranch({
          fixture,
          branch: 'feat/kept-worktree',
          file: 'feature.txt',
          text: 'feature\n',
        },);
        await writeFile(
          join(
            worktree,
            'uncommitted.txt',
          ),
          'not committed\n',
        );
        /**
         What the command answered.
         */
        const ran = await runLanding({
          fixture,
          input: JSON.stringify({
            find: 'kept-worktree',
            subject: 'feat(example): merge the branch whose worktree holds work',
            body: 'The worktree must stay.',
            checks: [],
            close: {},
            note: {},
            leave: [],
          },),
        },);
        expect(ran.status,).toBe(0,);
        expect(ran.stdout,).toContain('WORKTREE KEPT:',);
        expect(await pathExists(worktree,),).toBe(true,);
        /**
         Whether the uncommitted file is still in the kept worktree.
         */
        const kept = await readFile(
          join(
            worktree,
            'uncommitted.txt',
          ),
          { encoding: 'utf8', },
        );
        expect(kept,).toBe('not committed\n',);
      },
    },),
    it({
      name: 'lands a line of settings files in turn and runs each landed one\'s after command',
      fn: async () => {
        await using fixture = await makeFixture();
        await addBranch({
          fixture,
          branch: 'feat/line-branch',
          file: 'feature.txt',
          text: 'feature\n',
        },);
        /**
         The specification file's name inside the state folder.
         */
        const specification = 'line-spec.json';
        await writeFile(
          join(
            fixture.state,
            specification,
          ),
          JSON.stringify({
            find: 'line-branch',
            subject: 'feat(example): merge the line branch',
            body: 'A line of one landing.',
            checks: [],
            close: {},
            note: {},
            leave: [],
            after: [['mise', 'run', '//:after',],],
          },),
        );
        /**
         What the command answered.
         */
        const ran = await runLanding({
          fixture,
          args: ['--line', specification,],
        },);
        expect(ran.status,).toBe(0,);
        expect(ran.stdout,).toContain(`${specification} LANDED`,);
        expect(ran.stdout,).toContain('after it: mise run //:after exit 0',);
        expect(ran.stdout,).toContain('did not land: none',);
        /**
         What the landing wrote beside the specification.
         */
        const log = await readFile(
          join(
            fixture.state,
            'line-spec.log',
          ),
          { encoding: 'utf8', },
        );
        expect(log,).toContain('LANDED feat/line-branch',);
        expect(await loggedBy({ fixture, },),).toContain('mise run //:after',);
      },
    },),
    it({
      name: 'names a landed branch with a red check as on main in the line summary and closing line',
      fn: async () => {
        await using fixture = await makeFixture();
        await addBranch({
          fixture,
          branch: 'feat/red-line-branch',
          file: 'feature.txt',
          text: 'feature\n',
        },);
        /**
         The specification file's name inside the state folder.
         */
        const specification = 'red-line-spec.json';
        await writeFile(
          join(
            fixture.state,
            specification,
          ),
          JSON.stringify({
            find: 'red-line-branch',
            subject: 'feat(example): merge the red line branch',
            body: 'The branch lands and its check fails.',
            checks: ['example:test:unit',],
            close: { 301: 'Should not close.', },
            note: {},
            leave: [],
          },),
        );
        /**
         What the line command answered.
         */
        const ran = await runLanding({
          fixture,
          args: ['--line', specification,],
          extra: { STAND_IN_FAIL_CHECK: 'example:test:unit', },
        },);
        expect(ran.status,).toBe(0,);
        expect(ran.stdout,).toContain(`${specification} LANDED, RED`);
        expect(ran.stdout,).toContain('RED, no issue touched:',);
        expect(ran.stdout,).toContain('feat/red-line-branch landed on main and a check after the merge is red',);
        expect(ran.stdout,).toContain(`did not land: none; landed on main with RED checks: ${specification}`,);
        expect(ran.stdout,).not.toContain(`${specification} DID NOT LAND`,);
        /**
         What the landing wrote beside the specification.
         */
        const log = await readFile(
          join(
            fixture.state,
            'red-line-spec.log',
          ),
          { encoding: 'utf8', },
        );
        expect(log,).toContain('RED, no issue touched:',);
        /**
         The newest commit's subject, which proves the branch merged.
         */
        const subject = await gitIn({
          fixture,
          words: ['log', '--max-count=1', '--format=%s',],
          folder: fixture.repo,
        },);
        expect(subject.stdout.trim(),).toBe('feat(example): merge the red line branch',);
        expect(await loggedBy({ fixture, },),).not.toContain('gh issue',);
      },
    },),
    it({
      name: 'checks the merged commit alone, so an untracked file in the main checkout that would fail a check does not turn the landing red',
      fn: async () => {
        await using fixture = await makeFixture();
        await addBranch({
          fixture,
          branch: 'feat/untracked-in-main',
          file: 'feature.txt',
          text: 'feature\n',
        },);
        /**
         The untracked file another writer leaves in the main checkout.
         */
        const untracked = 'written-by-another-writer.txt';
        await writeFile(
          join(
            fixture.repo,
            untracked,
          ),
          'another writer\'s work\n',
        );
        /**
         What the command answered while the untracked file is there.
         */
        const ran = await runLanding({
          fixture,
          input: JSON.stringify({
            find: 'untracked-in-main',
            subject: 'feat(example): merge while another writer edits main',
            body: 'The checks must read the merged commit alone.',
            checks: ['example:test:unit',],
            close: {},
            note: {},
            leave: [],
          },),
          extra: { STAND_IN_FAIL_WHEN_FILE_IS_HERE: untracked, },
        },);
        expect(ran.status,).toBe(0,);
        expect(ran.stdout,).toContain('LANDED feat/untracked-in-main',);
        expect(ran.stdout,).not.toContain('RED, no issue touched:',);
        expect(await readFile(
          join(
            fixture.repo,
            untracked,
          ),
          { encoding: 'utf8', },
        ),).toBe('another writer\'s work\n',);
        /**
         What the main checkout's status says after the landing.
         */
        const statusAfter = await gitIn({
          fixture,
          words: ['status', '--short',],
          folder: fixture.repo,
        },);
        expect(statusAfter.stdout,).toContain(`?? ${untracked}`,);
        /**
         What Git lists as worktrees standing after the landing.
         */
        const worktrees = await gitIn({
          fixture,
          words: ['worktree', 'list', '--porcelain',],
          folder: fixture.repo,
        },);
        expect(worktrees.stdout,).not.toContain('landing-checks-',);
      },
    },),
    it({
      name: 'holds one lock so a commit on main waits until a landing that holds it ends',
      fn: async () => {
        await using fixture = await makeFixture();
        /**
         The branch's worktree.
         */
        const worktree = await addBranch({
          fixture,
          branch: 'feat/held-lock',
          file: 'feature.txt',
          text: 'feature\n',
        },);
        /**
         The file the slow stand-in check writes when it starts.
         */
        const started = join(
          fixture.path,
          'slow-check-started',
        );
        /**
         The file that releases the slow stand-in check.
         */
        const release = join(
          fixture.path,
          'slow-check-release',
        );
        /**
         The first landing, holding the lock while its check waits.
         */
        const first = runLanding({
          fixture,
          input: JSON.stringify({
            find: 'held-lock',
            subject: 'feat(example): merge the held branch',
            body: 'The check waits until the test releases it.',
            checks: ['slow:test',],
            close: {},
            note: {},
            leave: [],
          },),
          extra: {
            STAND_IN_WAIT_FOR: '//package/slow:test',
            STAND_IN_STARTED: started,
            STAND_IN_RELEASE: release,
          },
        },);
        await waitForFile({
          file: started,
          milliseconds: STARTED_MILLISECONDS,
        },);
        await writeFile(
          join(
            fixture.repo,
            'a-file.txt',
          ),
          'committed after the lock\n',
        );
        /**
         The commit on main, which waits for the lock.
         */
        const second = runLanding({
          fixture,
          args: ['--commit-on-main', 'docs(example): commit after the lock', 'a-file.txt',],
        },);
        /**
         Which of the two happened first: the waiting commit ending, or the test's wait.
         */
        const race = await Promise.race([
          second.then(function ended(result,) {
            return { ended: true, result, };
          },),
          wait(LOCK_HOLD_MILLISECONDS,)
            .then(function waited() {
              return { ended: false, result: undefined, };
            },),
        ],);
        expect(race.ended,).toBe(false,);
        await writeFile(
          release,
          'release\n',
        );
        const [firstRan, secondRan,] = await Promise.all([
          first,
          second,
        ],);
        expect(firstRan.status,).toBe(0,);
        expect(firstRan.stdout,).toContain('LANDED feat/held-lock',);
        expect(secondRan.status,).toBe(0,);
        expect(secondRan.stdout,).toContain('commit exit 0',);
        /**
         The newest commit's subject, which is the commit that waited for the lock.
         */
        const subject = await gitIn({
          fixture,
          words: ['log', '--max-count=1', '--format=%s',],
          folder: fixture.repo,
        },);
        expect(subject.stdout.trim(),).toBe('docs(example): commit after the lock',);
        expect(await pathExists(worktree,),).toBe(false,);
        /**
         Whether the lock directory was released.
         */
        const lockLeft = await pathExists(join(
          fixture.repo,
          '.git',
          'land-a-finished-branch-onto-main-one-at-a-time.lock',
        ),);
        expect(lockLeft,).toBe(false,);
      },
    },),
  ],
},);
