/**
 The landing command against throwaway repositories of its own: a clean merge that prints `LANDED`, a conflict that prints
 `NOT merged: conflicts` and leaves `main` untouched, a red check that prints `RED` and settles no issue, and a held lock that
 keeps a commit on main waiting until the landing ends.

 Each test has a home, a Git repository, a runs folder, a state folder and stand-ins for `pants`, `gh` and `file-enforcer` of its own.
 The real Git creates the branches, the merge and the worktree; no test reads or changes this repository's main checkout or
 touches any issue on GitHub.
 */

import { spawn, } from 'node:child_process';
import {
  chmod,
  mkdir,
  mkdtemp,
  readFile,
  readdir,
  rm,
  stat,
  symlink,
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
import { standingGitProgram, } from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';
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
 The stand-in `file-enforcer` program: a server process that holds its working folder until its `--idle-seconds` time passes
 and writes its PID to `STAND_IN_FILE_ENFORCER_READY` so the test can check that the landing waited for it to end.
 */
const STAND_IN_FILE_ENFORCER = String.raw`#!/usr/bin/env node
const fs = require('node:fs');
if (process.argv[2] === 'serve') {
  let idle = Number(process.env.FILE_ENFORCER_IDLE_SECONDS || '120');
  for (let at = 3; at < process.argv.length; at += 1) {
    if (process.argv[at] === '--idle-seconds' && process.argv[at + 1]) idle = Number(process.argv[at + 1]);
  }
  if (process.env.STAND_IN_FILE_ENFORCER_READY) {
    fs.writeFileSync(process.env.STAND_IN_FILE_ENFORCER_READY, String(process.pid));
  }
  setTimeout(function idleExit() { process.exit(0); }, idle * 1000);
}
`;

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
 await writeProgram({ folder: '/t/bin', name: 'launcher', body: 'exit 0', });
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
 Writes a stand-in `git` that lets the real Git add the checks worktree, then files a failed relink record for missing offline
 metadata and prints the wrapper line that names it.

 @param request - the fixture and the relink record id

 @example
 ```ts
 await writeGitQueuingFailedRelink({ fixture, recordId: 'relink-1', });
 ```
 */
async function writeGitQueuingFailedRelink({
  fixture,
  recordId,
}: {
  readonly fixture: Fixture;
  readonly recordId: string;
},): Promise<void> {
  await writeProgram({
    folder: fixture.bins,
    name: 'git',
    body: [
      'if [ "$1" = "worktree" ] && [ "$2" = "add" ] && [ "$3" = "--detach" ]; then',
      '  "$STAND_IN_REAL_GIT" "$@"',
      '  status=$?',
      '  if [ "$status" -eq 0 ]; then',
      '    mkdir -p .git/monochromatic-git-policy-cli/work/failed',
      `    printf '{"kind":"relink","lastFailure":"ERR_PNPM_META_FETCH_FAIL: ERR_PNPM_NO_OFFLINE_META: Failed to resolve @napi-rs/tar-freebsd-x64 in package mirror"}\\n' > ".git/monochromatic-git-policy-cli/work/failed/${recordId}"`,
      `    printf "monochromatic-git-policy-cli: the package-manager state of %s has work queued: pnpm will try to relink the copied node_modules here, because the commit service runs it after this command returns; its record ${recordId} shows its progress in the queue's states, queued in 0.0 s.\\n" "$4"`,
      '  fi',
      '  exit "$status"',
      'fi',
      'exec "$STAND_IN_REAL_GIT" "$@"',
    ].join('\n',),
  },);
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
   The test's runtime folder, short and owner-only.
   */
  const runtime = await mkdtemp(join(
    scratchRoot(),
    'fr-',
  ),);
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
    name: 'pants',
    body: [
      String.raw`printf 'pants %s\n' "$*" >> "$STAND_IN_LOG"`,
      'if [ -n "$STAND_IN_RED_WAVE_TARGET" ]; then',
      '  shift 2',
      '  targets=0',
      '  hasred=0',
      '  for word in "$@"; do',
      '    case "$word" in --) break ;; esac',
      '    targets=$((targets + 1))',
      '    case "$word" in *"$STAND_IN_RED_WAVE_TARGET"*) hasred=1 ;; esac',
      '  done',
      '  if [ "$targets" -gt 1 ]; then cat "$STAND_IN_WAVE_OUTPUT"; exit 1; fi',
      '  if [ "$hasred" = 1 ]; then cat "$STAND_IN_RED_OUTPUT"; exit 1; fi',
      '  exit 0',
      'fi',
      'if [ -n "$STAND_IN_FAIL_WHEN_FILE_IS_HERE" ] && [ -e "$STAND_IN_FAIL_WHEN_FILE_IS_HERE" ]; then',
      String.raw`  printf 'Error: %s is in the checked folder\n' "$STAND_IN_FAIL_WHEN_FILE_IS_HERE" >&2; exit 1`,
      'fi',
      'if [ -n "$STAND_IN_MAKE_CHECK_WORKTREE_UNDELETABLE" ]; then',
      '  chmod 500 "$(dirname "$PWD")"',
      'fi',
      'if [ -n "$STAND_IN_MAKE_CHECK_WORKTREE_FILES_UNDELETABLE" ]; then',
      '  chmod 500 "$PWD"',
      'fi',
      'if [ -n "$STAND_IN_START_FILE_ENFORCER_SERVER" ]; then',
      String.raw`  case "$*" in *"//:check.files"*)`,
      '    file-enforcer serve --root "$PWD" --idle-seconds "$FILE_ENFORCER_IDLE_SECONDS" </dev/null >/dev/null 2>&1 &',
      '    i=0',
      '    while [ ! -e "$STAND_IN_FILE_ENFORCER_READY" ] && [ "$i" -lt 500 ]; do sleep 0.02; i=$((i + 1)); done',
      '    ;;',
      '  esac',
      'fi',
      'if [ -n "$STAND_IN_FAIL_CHECK" ]; then',
      String.raw`  case "$*" in *"$STAND_IN_FAIL_CHECK"*) printf 'Error: boom\n' >&2; exit 1 ;; esac`,
      'fi',
      'if [ -n "$STAND_IN_RUN_NODE_SCRIPT" ]; then',
      String.raw`  node "$STAND_IN_RUN_NODE_SCRIPT" || exit 1`,
      'fi',
      'if [ -n "$STAND_IN_WAIT_FOR" ]; then',
      '  case "$*" in',
      '    *"$STAND_IN_WAIT_FOR"*)',
      '      : > "$STAND_IN_STARTED"',
      '      while [ ! -e "$STAND_IN_RELEASE" ]; do sleep 0.1; done',
      '      ;;',
      '  esac',
      'fi',
      'if [ -n "$STAND_IN_LEAVE_CHILD_IN_WORKTREE" ]; then',
      '  ( sleep 2 ) </dev/null >/dev/null 2>&1 &',
      String.raw`  printf '%s\n' "$!" > "$STAND_IN_CHILD_PID_FILE"`,
      'fi',
      'exit 0',
    ].join('\n',),
  },);
  await writeProgram({
    folder: bins,
    name: 'pnpm',
    body: [
      String.raw`printf 'pnpm %s\n' "$*" >> "$STAND_IN_LOG"`,
      'if [ -n "$STAND_IN_FAIL_PNPM" ]; then',
      String.raw`  printf 'Error: the stand-in pnpm could not relink this worktree\n' >&2; exit 1`,
      'fi',
      'if [ -n "$STAND_IN_LINK_WORKSPACE" ]; then',
      '  ln --symbolic --force --no-dereference ../packages/workspace-dep node_modules/workspace-dep',
      'fi',
      'exit 0',
    ].join('\n',),
  },);
  await writeFile(
    join(
      bins,
      'file-enforcer',
    ),
    STAND_IN_FILE_ENFORCER,
  );
  await chmod(
    join(
      bins,
      'file-enforcer',
    ),
    0o700,
  );
  await writeProgram({
    folder: bins,
    name: 'gh',
    body: [
      String.raw`printf 'gh %s\n' "$*" >> "$STAND_IN_LOG"`,
      'if [ -n "$STAND_IN_FAIL_GH" ]; then',
      String.raw`  printf 'Error: the stand-in gh refused the settlement\n' >&2; exit 1`,
      'fi',
      'exit 0',
    ].join('\n',),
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
      const deadline = Date.now() + 5_000;
      /* oxlint-disable eslint/no-await-in-loop -- a stand-in server left behind by a failed check exits on its own after two
         seconds, and removing its folder must wait for that so the test's own cleanup is not another failure. */
      for (;;) {
        try {
          await rm(
            path,
            {
              recursive: true,
              force: true,
            },
          );
          break;
        }
        catch (error) {
          if (Date.now() >= deadline) {
            throw error;
          }
          await wait(LOOK_MILLISECONDS,);
        }
      }
      /* oxlint-enable eslint/no-await-in-loop */
      await rm(
        runtime,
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
        expect(logged,).toContain('pants --no-pantsd export-codegen //package/example:test.unit //:check.files',);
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
      name: 'runs a converted check target through pants run and an adhoc_tool target through export-codegen',
      fn: async () => {
        await using fixture = await makeFixture();
        /**
         The branch's worktree, where the committed BUILD file is added.
         */
        const worktree = await addBranch({
          fixture,
          branch: 'feat/check-target-kinds',
          file: 'feature.txt',
          text: 'feature\n',
        },);
        await writeFile(
          join(
            worktree,
            'BUILD',
          ),
          'run_shell_command(\n    name="lint.skills",\n    command="exit 0",\n    workdir=".",\n)\n\nadhoc_tool(\n    name="lint.oxlint",\n    runnable="//:node",\n    args=["-e", ""],\n    workdir=".",\n)\n',
        );
        await gitIn({
          fixture,
          words: ['add', '--', 'BUILD',],
          folder: worktree,
        },);
        await gitIn({
          fixture,
          words: ['commit', '-q', '-m', 'add check targets',],
          folder: worktree,
        },);
        /**
         What the command answered with one check of each target kind.
         */
        const ran = await runLanding({
          fixture,
          input: JSON.stringify({
            find: 'check-target-kinds',
            subject: 'feat(example): merge checks of both Pants kinds',
            body: 'The landing reads each target kind from the committed BUILD.',
            checks: ['//:lint:skills -- .agents/skills', '//:lint:oxlint',],
            close: {},
            note: {},
            leave: [],
          },),
        },);
        expect(ran.status,).toBe(0,);
        expect(ran.stdout,).toContain('LANDED feat/check-target-kinds',);
        /**
         What the stand-ins logged.
         */
        const logged = await loggedBy({ fixture, },);
        expect(logged,).toContain('pants --no-pantsd run //:lint.skills -- .agents/skills',);
        expect(logged,).toContain('pants --no-pantsd export-codegen //:lint.oxlint',);
        expect(logged,).not.toContain(['pants --no-pantsd export-codegen', '//:lint.skills'].join(' '),);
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
      name: 'lets a conflict on a built file reach the merge and lands when the merge rebuilds it',
      fn: async () => {
        await using fixture = await makeFixture();
        await addBranch({
          fixture,
          branch: 'feat/built-file-conflict',
          file: 'built.txt',
          text: 'branch build\n',
        },);
        await writeFile(
          join(
            fixture.repo,
            'built.txt',
          ),
          'main build\n',
        );
        await gitIn({
          fixture,
          words: ['add', '--', 'built.txt',],
          folder: fixture.repo,
        },);
        await gitIn({
          fixture,
          words: ['commit', '-q', '-m', 'main build',],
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
        // Stand-in for the wrapper's merge: it resolves the conflicted built file by taking main's side and lands.
        await writeProgram({
          folder: fixture.bins,
          name: 'git',
          body: [
            'word="$1"',
            'shift',
            'if [ "$word" = "merge" ]; then',
            '  exec "$STAND_IN_REAL_GIT" "$word" --strategy-option=ours "$@"',
            'fi',
            'exec "$STAND_IN_REAL_GIT" "$word" "$@"',
          ].join('\n',),
        },);
        /**
         What the command answered with both sides having changed the built file.
         */
        const ran = await runLanding({
          fixture,
          input: JSON.stringify({
            find: 'built-file-conflict',
            subject: 'feat(example): merge the built-file conflict',
            body: 'The wrapper rebuilds the built file.',
            checks: [],
            close: {},
            note: {},
            leave: [],
          },),
          extra: { STAND_IN_REAL_GIT: standingGitProgram, },
        },);
        expect(ran.status,).toBe(0,);
        expect(`${ran.stdout}${ran.stderr}`,).toContain('conflicts 1',);
        expect(`${ran.stdout}${ran.stderr}`,).toContain('LANDED feat/built-file-conflict',);
        expect(`${ran.stdout}${ran.stderr}`,).not.toContain('NOT merged',);
        /**
         What main points at after the landing.
         */
        const after = await gitIn({
          fixture,
          words: ['rev-parse', 'main',],
          folder: fixture.repo,
        },);
        expect(after.stdout,).not.toBe(before.stdout,);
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
          extra: { STAND_IN_FAIL_CHECK: '//package/example:test.unit', },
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
        expect(logged,).toContain('pants --no-pantsd export-codegen //package/example:test.unit //:check.files',);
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
            after: [['pants', '--no-pantsd', 'export-codegen', '//:after',],],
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
        expect(ran.stdout,).toContain('after it: pants --no-pantsd export-codegen //:after exit 0',);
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
        expect(await loggedBy({ fixture, },),).toContain('pants --no-pantsd export-codegen //:after',);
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
          extra: { STAND_IN_FAIL_CHECK: '//package/example:test.unit', },
        },);
        expect(ran.status,).toBe(1,);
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
      name: 'names a merged branch whose checks worktree could not relink as landed on main with its checks not run in a line',
      fn: async () => {
        await using fixture = await makeFixture();
        await writeFile(
          join(
            fixture.repo,
            'pnpm-lock.yaml',
          ),
          'lockfileVersion: \'9.0\'\n',
        );
        await mkdir(
          join(
            fixture.repo,
            'node_modules',
          ),
          { recursive: true, },
        );
        await writeFile(
          join(
            fixture.repo,
            'node_modules',
            'keep.txt',
          ),
          'the checks worktree has a node_modules folder for pnpm to relink\n',
        );
        await gitIn({
          fixture,
          words: [
            'add',
            '--',
            'pnpm-lock.yaml',
            'node_modules',
          ],
          folder: fixture.repo,
        },);
        await gitIn({
          fixture,
          words: ['commit', '-q', '-m', 'add a lockfile and a node_modules folder',],
          folder: fixture.repo,
        },);
        await addBranch({
          fixture,
          branch: 'feat/unrelinked-checks-line',
          file: 'feature.txt',
          text: 'feature\n',
        },);
        /**
         The specification file's name inside the state folder.
         */
        const specification = 'unrelinked-checks-line-spec.json';
        await writeFile(
          join(
            fixture.state,
            specification,
          ),
          JSON.stringify({
            find: 'unrelinked-checks-line',
            subject: 'feat(example): merge the branch whose checks worktree cannot relink',
            body: 'The branch is on main even though its checks were not run.',
            checks: ['example:test:unit',],
            close: { 401: 'Should not close.', },
            note: { 402: 'Should not note.', },
            leave: [],
            after: [['pants', '--no-pantsd', 'export-codegen', '//:after',],],
          },),
        );
        /**
         What the line command answered while pnpm could not relink the checks worktree.
         */
        const ran = await runLanding({
          fixture,
          args: ['--line', specification,],
          extra: { STAND_IN_FAIL_PNPM: '1', },
        },);
        expect(ran.status,).toBe(1,);
        expect(ran.stdout,).toContain(`${specification} LANDED, CHECKS NOT RUN: the branch is on main and its checks were not run`);
        expect(ran.stdout,).toContain('CHECKS NOT RUN, no issue touched:');
        expect(ran.stdout,).toContain('feat/unrelinked-checks-line landed on main and its checks were not run');
        expect(ran.stdout,).toContain('pnpm install --offline --frozen-lockfile could not relink the checks worktree');
        expect(ran.stdout,).toContain(`did not land: none; landed on main with checks not run: ${specification}`);
        expect(ran.stdout,).not.toContain(`${specification} DID NOT LAND`);
        expect(ran.stdout,).not.toContain(`did not land: ${specification}`);
        /**
         The log beside the specification, which keeps the same verdict.
         */
        const log = await readFile(
          join(
            fixture.state,
            'unrelinked-checks-line-spec.log',
          ),
          { encoding: 'utf8', },
        );
        expect(log,).toContain('CHECKS NOT RUN, no issue touched:');
        expect(log,).toContain('feat/unrelinked-checks-line landed on main and its checks were not run');
        /**
         The newest commit's subject, which proves the branch merged.
         */
        const subject = await gitIn({
          fixture,
          words: ['log', '--max-count=1', '--format=%s',],
          folder: fixture.repo,
        },);
        expect(subject.stdout.trim(),).toBe('feat(example): merge the branch whose checks worktree cannot relink',);
        /**
         What the stand-ins logged: pnpm was tried, no check ran, no after command ran and no issue was touched.
         */
        const logged = await loggedBy({ fixture, },);
        expect(logged,).toContain('pnpm install --offline --frozen-lockfile',);
        expect(logged,).not.toContain('pants ',);
        expect(logged,).not.toContain('gh issue',);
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
      name: 'prints a single merged branch whose checks worktree could not relink as on main with its checks not run',
      fn: async () => {
        await using fixture = await makeFixture();
        await writeFile(
          join(
            fixture.repo,
            'pnpm-lock.yaml',
          ),
          'lockfileVersion: \'9.0\'\n',
        );
        await mkdir(
          join(
            fixture.repo,
            'node_modules',
          ),
          { recursive: true, },
        );
        await writeFile(
          join(
            fixture.repo,
            'node_modules',
            'keep.txt',
          ),
          'the checks worktree has a node_modules folder for pnpm to relink\n',
        );
        await gitIn({
          fixture,
          words: [
            'add',
            '--',
            'pnpm-lock.yaml',
            'node_modules',
          ],
          folder: fixture.repo,
        },);
        await gitIn({
          fixture,
          words: ['commit', '-q', '-m', 'add a lockfile and a node_modules folder',],
          folder: fixture.repo,
        },);
        await addBranch({
          fixture,
          branch: 'feat/unrelinked-checks',
          file: 'feature.txt',
          text: 'feature\n',
        },);
        /**
         What the single landing answered while pnpm could not relink the checks worktree.
         */
        const ran = await runLanding({
          fixture,
          input: JSON.stringify({
            find: 'unrelinked-checks',
            subject: 'feat(example): merge the branch whose checks cannot start',
            body: 'The branch is on main even though its checks were not run.',
            checks: ['example:test:unit',],
            close: { 501: 'Should not close.', },
            note: {},
            leave: [],
          },),
          extra: { STAND_IN_FAIL_PNPM: '1', },
        },);
        expect(ran.status,).toBe(1,);
        expect(ran.stdout,).toContain('CHECKS NOT RUN, no issue touched:');
        expect(ran.stdout,).toContain('feat/unrelinked-checks landed on main and its checks were not run');
        expect(ran.stdout,).toContain('pnpm install --offline --frozen-lockfile could not relink the checks worktree');
        expect(ran.stdout,).not.toContain('LANDED feat/unrelinked-checks');
        /**
         The newest commit's subject, which proves the branch merged.
         */
        const subject = await gitIn({
          fixture,
          words: ['log', '--max-count=1', '--format=%s',],
          folder: fixture.repo,
        },);
        expect(subject.stdout.trim(),).toBe('feat(example): merge the branch whose checks cannot start',);
        /**
         What the stand-ins logged: pnpm was tried, no check ran and no issue was touched.
         */
        const logged = await loggedBy({ fixture, },);
        expect(logged,).toContain('pnpm install --offline --frozen-lockfile',);
        expect(logged,).not.toContain('pants ',);
        expect(logged,).not.toContain('gh issue',);
      },
    },),
    it({
      name: 'runs a check that imports a workspace dependency in the checks worktree, after its package links are relinked',
      fn: async () => {
        await using fixture = await makeFixture();
        await mkdir(
          join(
            fixture.repo,
            'packages',
            'workspace-dep',
          ),
          { recursive: true, },
        );
        await writeFile(
          join(
            fixture.repo,
            'packages',
            'workspace-dep',
            'package.json',
          ),
          JSON.stringify({
            name: 'workspace-dep',
            type: 'module',
            main: 'index.js',
          },),
        );
        await writeFile(
          join(
            fixture.repo,
            'packages',
            'workspace-dep',
            'index.js',
          ),
          'export const value = \'workspace dependency loaded\';\n',
        );
        await writeFile(
          join(
            fixture.repo,
            'pnpm-lock.yaml',
          ),
          'lockfileVersion: \'9.0\'\n',
        );
        await writeFile(
          join(
            fixture.repo,
            'check-import.mjs',
          ),
          'import { value } from \'workspace-dep\';\nif (value !== \'workspace dependency loaded\') {\n  throw new Error(\'the workspace dependency did not load\');\n}\n',
        );
        await mkdir(
          join(
            fixture.repo,
            'node_modules',
          ),
          { recursive: true, },
        );
        await symlink(
          './.pnpm/broken/workspace-dep',
          join(
            fixture.repo,
            'node_modules',
            'workspace-dep',
          ),
        );
        await gitIn({
          fixture,
          words: [
            'add',
            '--',
            'packages',
            'pnpm-lock.yaml',
            'check-import.mjs',
            'node_modules',
          ],
          folder: fixture.repo,
        },);
        await gitIn({
          fixture,
          words: ['commit', '-q', '-m', 'add the workspace dependency and its broken link',],
          folder: fixture.repo,
        },);
        await addBranch({
          fixture,
          branch: 'feat/workspace-import',
          file: 'feature.txt',
          text: 'feature\n',
        },);
        /**
         What the landing answered while its check imports the workspace dependency.
         */
        const ran = await runLanding({
          fixture,
          input: JSON.stringify({
            find: 'workspace-import',
            subject: 'feat(example): merge a branch whose check imports a workspace dependency',
            body: 'The check must read a worktree whose package links resolve.',
            checks: ['example:test:unit',],
            close: {},
            note: {},
            leave: [],
          },),
          extra: {
            STAND_IN_RUN_NODE_SCRIPT: 'check-import.mjs',
            STAND_IN_LINK_WORKSPACE: '1',
          },
        },);
        expect(ran.status,).toBe(0,);
        expect(ran.stdout,).toContain('LANDED feat/workspace-import',);
        expect(ran.stdout,).not.toContain('RED, no issue touched:',);
        /**
         What the stand-ins logged.
         */
        const logged = await loggedBy({ fixture, },);
        expect(logged,).toContain('pnpm install --offline --frozen-lockfile',);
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
      name: 'waits for the file-enforcer server to end before removing the checks worktree and still reports a red merge as LANDED, RED',
      fn: async () => {
        await using fixture = await makeFixture();
        await addBranch({
          fixture,
          branch: 'feat/server-holding-worktree',
          file: 'feature.txt',
          text: 'feature\n',
        },);
        /**
         The specification file's name inside the state folder.
         */
        const specification = 'server-holding-spec.json';
        await writeFile(
          join(
            fixture.state,
            specification,
          ),
          JSON.stringify({
            find: 'server-holding-worktree',
            subject: 'feat(example): merge a red branch whose check leaves a server',
            body: 'The server must be ended before the checks worktree is removed.',
            checks: ['example:test:unit',],
            close: {},
            note: {},
            leave: [],
          },),
        );
        /**
         The file the stand-in file-enforcer server writes when it listens.
         */
        const ready = join(
          fixture.path,
          'file-enforcer-ready',
        );
        /**
         What the line command answered.
         */
        const ran = await runLanding({
          fixture,
          args: ['--line', specification,],
          extra: {
            STAND_IN_FAIL_CHECK: '//package/example:test.unit',
            STAND_IN_START_FILE_ENFORCER_SERVER: '1',
            STAND_IN_FILE_ENFORCER_READY: ready,
          },
        },);
        expect(ran.status,).toBe(1,);
        expect(ran.stdout,).toContain(`${specification} LANDED, RED`);
        expect(ran.stdout,).toContain('RED, no issue touched:',);
        expect(ran.stdout,).not.toContain(`${specification} DID NOT LAND`);
        /**
         The PID the stand-in server wrote when it started.
         */
        const pid = (await readFile(
          ready,
          { encoding: 'utf8', },
        )).trim();
        expect(await pathExists(`/proc/${pid}`,),).toBe(false,);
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
      name: 'reports a red merge as LANDED, RED even when the checks worktree cannot be removed',
      fn: async () => {
        await using fixture = await makeFixture();
        await addBranch({
          fixture,
          branch: 'feat/unremovable-checks',
          file: 'feature.txt',
          text: 'feature\n',
        },);
        /**
         The specification file's name inside the state folder.
         */
        const specification = 'unremovable-spec.json';
        await writeFile(
          join(
            fixture.state,
            specification,
          ),
          JSON.stringify({
            find: 'unremovable-checks',
            subject: 'feat(example): merge a red branch whose checks worktree stays',
            body: 'The landing verdict must still say the branch is on main.',
            checks: ['example:test:unit',],
            close: {},
            note: {},
            leave: [],
          },),
        );
        /**
         What the line command answered while the checks worktree could not be removed.
         */
        const ran = await runLanding({
          fixture,
          args: ['--line', specification,],
          extra: {
            STAND_IN_FAIL_CHECK: '//package/example:test.unit',
            STAND_IN_MAKE_CHECK_WORKTREE_UNDELETABLE: '1',
          },
        },);
        await chmod(
          join(
            fixture.repo,
            '.claude',
            'worktrees',
          ),
          0o755,
        );
        expect(ran.status,).toBe(1,);
        expect(ran.stdout,).toContain(`${specification} LANDED, RED`);
        expect(ran.stdout,).toContain('checks worktree left behind:');
        expect(ran.stdout,).not.toContain(`${specification} DID NOT LAND`);
        /**
         What the landing wrote beside the specification.
         */
        const log = await readFile(
          join(
            fixture.state,
            'unremovable-spec.log',
          ),
          { encoding: 'utf8', },
        );
        expect(log,).toContain('checks worktree could not be removed:');
        expect(ran.stdout,).toContain('landed on main with checks worktree left: ');
      },
    },),
    it({
      name: 'waits for a process still working in the checks worktree before removing it',
      timeout: 60_000,
      fn: async () => {
        await using fixture = await makeFixture();
        await addBranch({
          fixture,
          branch: 'feat/worktree-child',
          file: 'feature.txt',
          text: 'feature\n',
        },);
        /**
         The file the stand-in check writes its child's process number into.
         */
        const childPidFile = join(fixture.path, 'child-in-worktree.pid',);
        await writeProgram({
          folder: fixture.bins,
          name: 'git',
          body: [
            'if [ "$1" = "worktree" ] && [ "$2" = "remove" ] && [ -n "$STAND_IN_CHILD_PID_FILE" ] && [ -s "$STAND_IN_CHILD_PID_FILE" ]; then',
            '  pid=$(cat "$STAND_IN_CHILD_PID_FILE")',
            '  if kill -0 "$pid" 2>/dev/null; then',
            String.raw`    printf 'a holder process %s still works in the checks worktree\n' "$pid" >&2`,
            '    exit 1',
            '  fi',
            'fi',
            'exec "$STAND_IN_REAL_GIT" "$@"',
          ].join('\n',),
        },);
        /**
         What the landing answered while its check left a child working in the checks worktree.
         */
        const ran = await runLanding({
          fixture,
          input: JSON.stringify({
            find: 'worktree-child',
            subject: 'feat(example): merge a branch whose check leaves a child in the worktree',
            body: 'The landing waits for the child before removing the checks worktree.',
            checks: [],
            close: {},
            note: {},
            leave: [],
          },),
          extra: {
            STAND_IN_REAL_GIT: standingGitProgram,
            STAND_IN_LEAVE_CHILD_IN_WORKTREE: '1',
            STAND_IN_CHILD_PID_FILE: childPidFile,
          },
        },);
        expect(ran.status,).toBe(0,);
        expect(ran.stdout,).toContain('LANDED feat/worktree-child',);
        /**
         The child's process number, which its check left behind in the checks worktree.
         */
        const childPid = (await readFile(
          childPidFile,
          { encoding: 'utf8', },
        )).trim();
        expect(await pathExists(`/proc/${childPid}`,),).toBe(false,);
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
      name: 'tries the checks worktree removal again after a failure and lands',
      fn: async () => {
        await using fixture = await makeFixture();
        await addBranch({
          fixture,
          branch: 'feat/removal-retried',
          file: 'feature.txt',
          text: 'feature\n',
        },);
        await writeProgram({
          folder: fixture.bins,
          name: 'git',
          body: [
            'if [ "$1" = "worktree" ] && [ "$2" = "remove" ] && [ -n "$STAND_IN_FAIL_REMOVE_ONCE" ] && [ ! -e "$STAND_IN_REMOVE_FAILED_ONCE" ]; then',
            '  : > "$STAND_IN_REMOVE_FAILED_ONCE"',
            String.raw`  printf 'git worktree remove: the mounted clone is still busy\n' >&2`,
            '  exit 1',
            'fi',
            'exec "$STAND_IN_REAL_GIT" "$@"',
          ].join('\n',),
        },);
        /**
         The file the stand-in writes when its first removal fails.
         */
        const failedOnce = join(fixture.path, 'remove-failed-once',);
        /**
         What the landing answered while the first removal failed and the second succeeded.
         */
        const ran = await runLanding({
          fixture,
          input: JSON.stringify({
            find: 'removal-retried',
            subject: 'feat(example): merge a branch whose worktree removal is tried again',
            body: 'The first removal fails and the wrapper succeeds on the second try.',
            checks: [],
            close: {},
            note: {},
            leave: [],
          },),
          extra: {
            STAND_IN_REAL_GIT: standingGitProgram,
            STAND_IN_FAIL_REMOVE_ONCE: '1',
            STAND_IN_REMOVE_FAILED_ONCE: failedOnce,
          },
        },);
        expect(await pathExists(failedOnce,),).toBe(true,);
        expect(ran.status,).toBe(0,);
        expect(ran.stdout,).toContain('LANDED feat/removal-retried',);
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
      name: 'names a checks worktree it left behind in its last line and exits non-zero',
      fn: async () => {
        await using fixture = await makeFixture();
        await addBranch({
          fixture,
          branch: 'feat/worktree-left',
          file: 'feature.txt',
          text: 'feature\n',
        },);
        await writeProgram({
          folder: fixture.bins,
          name: 'git',
          body: [
            'if [ "$1" = "worktree" ] && [ "$2" = "remove" ] && [ -n "$STAND_IN_REFUSE_REMOVE" ]; then',
            String.raw`  printf 'git worktree remove: the worktree stayed\n' >&2`,
            '  exit 1',
            'fi',
            'exec "$STAND_IN_REAL_GIT" "$@"',
          ].join('\n',),
        },);
        /**
         What the landing answered when every wrapper removal failed.
         */
        const ran = await runLanding({
          fixture,
          input: JSON.stringify({
            find: 'worktree-left',
            subject: 'feat(example): merge a branch whose checks worktree stays',
            body: 'The landing names the worktree left behind on its last line.',
            checks: [],
            close: {},
            note: {},
            leave: [],
          },),
          extra: {
            STAND_IN_REAL_GIT: standingGitProgram,
            STAND_IN_REFUSE_REMOVE: '1',
          },
        },);
        expect(ran.status,).toBe(1,);
        /**
         The landing's last line.
         */
        const lastLine = ran.stdout.trim()
          .split('\n',)
          .at(-1) ?? '';
        expect(lastLine,).toContain('LANDED, CHECKS WORKTREE LEFT: feat/worktree-left landed on main but its checks worktree could not be removed:',);
        /**
         What Git lists as worktrees standing after the landing.
         */
        const worktrees = await gitIn({
          fixture,
          words: ['worktree', 'list', '--porcelain',],
          folder: fixture.repo,
        },);
        expect(worktrees.stdout,).toContain('landing-checks-',);
      },
    },),
    it({
      name: 'removes an earlier landing\'s checks worktree that a failed removal left, once its landing process ended',
      fn: async () => {
        await using fixture = await makeFixture();
        await addBranch({
          fixture,
          branch: 'feat/leftover-checks',
          file: 'feature.txt',
          text: 'feature\n',
        },);
        // The wrapper's removal fails during the first landing while its worktree is still registered and standing, as a
        // mounted clone's does; the second landing's wrapper removes it once the first process has ended.
        await writeProgram({
          folder: fixture.bins,
          name: 'git',
          body: [
            'if [ "$1" = "worktree" ] && [ "$2" = "remove" ] && [ -n "$STAND_IN_REFUSE_CHECK_WORKTREE_REMOVE" ]; then',
            String.raw`  printf 'git worktree remove: the mounted clone is still busy\n' >&2`,
            '  exit 1',
            'fi',
            'exec "$STAND_IN_REAL_GIT" "$@"',
          ].join('\n',),
        },);
        /**
         The first landing's specification file name.
         */
        const firstSpecification = 'leftover-checks-spec.json';
        await writeFile(
          join(
            fixture.state,
            firstSpecification,
          ),
          JSON.stringify({
            find: 'leftover-checks',
            subject: 'feat(example): merge a branch whose checks worktree stays',
            body: 'The next landing removes the earlier checks worktree.',
            checks: ['example:test:unit',],
            close: {},
            note: {},
            leave: [],
          },),
        );
        /**
         What the first landing answered while the checks worktree could not be removed.
         */
        const first = await runLanding({
          fixture,
          args: ['--line', firstSpecification,],
          extra: {
            STAND_IN_FAIL_CHECK: '//package/example:test.unit',
            STAND_IN_REAL_GIT: standingGitProgram,
            STAND_IN_REFUSE_CHECK_WORKTREE_REMOVE: '1',
          },
        },);
        expect(first.status,).toBe(1,);
        /**
         The records the first landing wrote under the checkout's Git folder.
         */
        const records = await readdir(join(
          fixture.repo,
          '.git',
          'landing-checks-worktrees-left',
        ),);
        expect(records.length,).toBeGreaterThan(0,);
        /**
         The record the first landing wrote.
         */
        const record = JSON.parse(await readFile(
          join(
            fixture.repo,
            '.git',
            'landing-checks-worktrees-left',
            records[0] ?? '',
          ),
          'utf8',
        ),) as { readonly worktree: string; readonly pid: number; };
        /**
         The checks worktree the first landing left.
         */
        const leftover = record.worktree;
        expect(await pathExists(leftover,),).toBe(true,);
        await addBranch({
          fixture,
          branch: 'feat/after-leftover',
          file: 'after.txt',
          text: 'after\n',
        },);
        /**
         What the next landing answered.
         */
        const second = await runLanding({
          fixture,
          input: JSON.stringify({
            find: 'after-leftover',
            subject: 'feat(example): merge after the leftover checks worktree',
            body: 'The next landing removes the earlier checks worktree.',
            checks: [],
            close: {},
            note: {},
            leave: [],
          },),
          extra: { STAND_IN_REAL_GIT: standingGitProgram, },
        },);
        expect(second.status,).toBe(0,);
        expect(second.stdout,).toContain(`earlier landing's checks worktree gone: ${leftover}`,);
        expect(await pathExists(leftover,),).toBe(false,);
        /**
         What Git lists as worktrees after the next landing.
         */
        const listedAfterSecond = await gitIn({
          fixture,
          words: ['worktree', 'list', '--porcelain',],
          folder: fixture.repo,
        },);
        expect(listedAfterSecond.stdout,).not.toContain('landing-checks-',);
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
      name: 'adds a package build before a check only when the package\'s Pants target does not already depend on build',
      fn: async () => {
        await using fixture = await makeFixture();
        await Promise.all([
          {
            name: 'example',
            dependencies: '":sources", ":build"',
          },
          {
            name: 'other',
            dependencies: '":sources", ":build_outputs"',
          },
        ].map(async function writePackage({ name, dependencies, },) {
          await mkdir(
            join(
              fixture.repo,
              'package',
              name,
            ),
            { recursive: true, },
          );
          await writeFile(
            join(
              fixture.repo,
              'package',
              name,
              'BUILD',
            ),
            `adhoc_tool(\n    name="build",\n    execution_dependencies=[":sources"],\n)\n\nadhoc_tool(\n    name="test.unit",\n    execution_dependencies=[${dependencies}],\n)\n`,
          );
        },),);
        await gitIn({
          fixture,
          words: ['add', '--', 'package',],
          folder: fixture.repo,
        },);
        await gitIn({
          fixture,
          words: ['commit', '-q', '-m', 'add two packages with a build task',],
          folder: fixture.repo,
        },);
        await addBranch({
          fixture,
          branch: 'feat/package-builds',
          file: 'feature.txt',
          text: 'feature\n',
        },);
        /**
         What the command answered with one check whose Pants target builds and one whose target does not.
         */
        const ran = await runLanding({
          fixture,
          input: JSON.stringify({
            find: 'package-builds',
            subject: 'feat(example): merge a branch checking two packages',
            body: 'One Pants target builds as a dependency and the other needs a build first.',
            checks: ['example:test:unit', 'other:test:unit',],
            close: {},
            note: {},
            leave: [],
          },),
        },);
        expect(ran.status,).toBe(0,);
        expect(ran.stdout,).toContain('LANDED feat/package-builds',);
        /**
         What the stand-ins logged.
         */
        const logged = await loggedBy({ fixture, },);
        expect(logged,).toContain('pants --no-pantsd export-codegen //package/example:test.unit',);
        expect(logged,).not.toContain('//package/example:build',);
        expect(logged,).toContain('pants --no-pantsd export-codegen //package/other:build',);
        expect(logged.indexOf('//package/other:build',),).toBeLessThan(logged.indexOf('//package/other:test.unit',),);
      },
    },),
    it({
      name: 'adds no build before a package check whose BUILD declares no build target',
      fn: async () => {
        await using fixture = await makeFixture();
        await mkdir(
          join(
            fixture.repo,
            'package',
            'nobuild',
          ),
          { recursive: true, },
        );
        await writeFile(
          join(
            fixture.repo,
            'package',
            'nobuild',
            'BUILD',
          ),
          'adhoc_tool(\n    name="test.unit",\n    runnable="//:node",\n    args=["-e", ""],\n    workdir=".",\n)\n',
        );
        await gitIn({
          fixture,
          words: ['add', '--', 'package',],
          folder: fixture.repo,
        },);
        await gitIn({
          fixture,
          words: ['commit', '-q', '-m', 'add a package without a build target',],
          folder: fixture.repo,
        },);
        await addBranch({
          fixture,
          branch: 'feat/no-build-target',
          file: 'feature.txt',
          text: 'feature\n',
        },);
        /**
         What the command answered with a check of a package whose BUILD declares no build target.
         */
        const ran = await runLanding({
          fixture,
          input: JSON.stringify({
            find: 'no-build-target',
            subject: 'feat(example): merge a branch checking a package with no build target',
            body: 'The package declares no build target, so no build may be added.',
            checks: ['nobuild:test:unit',],
            close: {},
            note: {},
            leave: [],
          },),
        },);
        expect(ran.status,).toBe(0,);
        expect(ran.stdout,).toContain('LANDED feat/no-build-target',);
        /**
         What the stand-ins logged.
         */
        const logged = await loggedBy({ fixture, },);
        expect(logged,).toContain('pants --no-pantsd export-codegen //package/nobuild:test.unit',);
        expect(logged,).not.toContain('//package/nobuild:build',);
      },
    },),
    it({
      name: 'adds no build before a run_shell_command check target that depends on :build',
      fn: async () => {
        await using fixture = await makeFixture();
        await mkdir(
          join(
            fixture.repo,
            'package',
            'shellbuild',
          ),
          { recursive: true, },
        );
        await writeFile(
          join(
            fixture.repo,
            'package',
            'shellbuild',
            'BUILD',
          ),
          'run_shell_command(\n    name="build",\n    command="exit 0",\n    execution_dependencies=[":sources"],\n    workdir=".",\n)\n\nrun_shell_command(\n    name="test.unit",\n    command="exit 0",\n    execution_dependencies=[":sources", ":build"],\n    workdir=".",\n)\n',
        );
        await gitIn({
          fixture,
          words: ['add', '--', 'package',],
          folder: fixture.repo,
        },);
        await gitIn({
          fixture,
          words: ['commit', '-q', '-m', 'add a package whose shell check depends on build',],
          folder: fixture.repo,
        },);
        await addBranch({
          fixture,
          branch: 'feat/shell-check-builds',
          file: 'feature.txt',
          text: 'feature\n',
        },);
        /**
         What the command answered with a run_shell_command check that depends on build.
         */
        const ran = await runLanding({
          fixture,
          input: JSON.stringify({
            find: 'shell-check-builds',
            subject: 'feat(example): merge a branch checking a shell target that builds',
            body: 'The run_shell_command check depends on build, so no build may be added.',
            checks: ['shellbuild:test:unit',],
            close: {},
            note: {},
            leave: [],
          },),
        },);
        expect(ran.status,).toBe(0,);
        expect(ran.stdout,).toContain('LANDED feat/shell-check-builds',);
        /**
         What the stand-ins logged.
         */
        const logged = await loggedBy({ fixture, },);
        expect(logged,).toContain('pants --no-pantsd run //package/shellbuild:test.unit',);
        expect(logged,).not.toContain('//package/shellbuild:build',);
      },
    },),
    it({
      name: 'adds a build before an adhoc_tool check target that declares a build but does not depend on it',
      fn: async () => {
        await using fixture = await makeFixture();
        await mkdir(
          join(
            fixture.repo,
            'package',
            'adhocwithbuild',
          ),
          { recursive: true, },
        );
        await writeFile(
          join(
            fixture.repo,
            'package',
            'adhocwithbuild',
            'BUILD',
          ),
          'adhoc_tool(\n    name="build",\n    execution_dependencies=[":sources"],\n)\n\nadhoc_tool(\n    name="test.unit",\n    execution_dependencies=[":sources"],\n)\n',
        );
        await gitIn({
          fixture,
          words: ['add', '--', 'package',],
          folder: fixture.repo,
        },);
        await gitIn({
          fixture,
          words: ['commit', '-q', '-m', 'add a package whose check does not depend on build',],
          folder: fixture.repo,
        },);
        await addBranch({
          fixture,
          branch: 'feat/adhoc-needs-build',
          file: 'feature.txt',
          text: 'feature\n',
        },);
        /**
         What the command answered with an adhoc_tool check that does not depend on build.
         */
        const ran = await runLanding({
          fixture,
          input: JSON.stringify({
            find: 'adhoc-needs-build',
            subject: 'feat(example): merge a branch checking an ad hoc target that needs a build',
            body: 'The adhoc_tool check does not depend on build, so a build must be added before it.',
            checks: ['adhocwithbuild:test:unit',],
            close: {},
            note: {},
            leave: [],
          },),
        },);
        expect(ran.status,).toBe(0,);
        expect(ran.stdout,).toContain('LANDED feat/adhoc-needs-build',);
        /**
         What the stand-ins logged.
         */
        const logged = await loggedBy({ fixture, },);
        expect(logged,).toContain('pants --no-pantsd export-codegen //package/adhocwithbuild:build',);
        expect(logged.indexOf('//package/adhocwithbuild:build',),).toBeLessThan(
          logged.indexOf('//package/adhocwithbuild:test.unit',),
        );
      },
    },),
    it({
      name: 'holds the lock across the merge so a commit on main waits while that merge runs',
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
         The file the slow stand-in merge writes when it starts.
         */
        const started = join(
          fixture.path,
          'merge-started',
        );
        /**
         The file that releases the slow stand-in merge.
         */
        const release = join(
          fixture.path,
          'merge-release',
        );
        await writeProgram({
          folder: fixture.bins,
          name: 'git',
          body: [
            'if [ "$1" = "merge" ] && [ -n "$STAND_IN_WAIT_FOR_MERGE" ]; then',
            '  : > "$STAND_IN_MERGE_STARTED"',
            '  while [ ! -e "$STAND_IN_MERGE_RELEASE" ]; do sleep 0.1; done',
            'fi',
            'exec "$STAND_IN_REAL_GIT" "$@"',
          ].join('\n',),
        },);
        /**
         The first landing, holding the lock while its merge waits.
         */
        const first = runLanding({
          fixture,
          input: JSON.stringify({
            find: 'held-lock',
            subject: 'feat(example): merge the held branch',
            body: 'The merge waits until the test releases it.',
            checks: [],
            close: {},
            note: {},
            leave: [],
          },),
          extra: {
            STAND_IN_REAL_GIT: standingGitProgram,
            STAND_IN_WAIT_FOR_MERGE: '1',
            STAND_IN_MERGE_STARTED: started,
            STAND_IN_MERGE_RELEASE: release,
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
          extra: { STAND_IN_REAL_GIT: standingGitProgram, },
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
    it({
      name: 'lets a second landing merge while the first landing\'s checks wait on an event',
      fn: async () => {
        await using fixture = await makeFixture();
        await addBranch({
          fixture,
          branch: 'feat/overlap-first',
          file: 'first.txt',
          text: 'first\n',
        },);
        await addBranch({
          fixture,
          branch: 'feat/overlap-second',
          file: 'second.txt',
          text: 'second\n',
        },);
        /**
         The file the first landing's slow check writes when it starts.
         */
        const started = join(
          fixture.path,
          'first-check-started',
        );
        /**
         The file that releases the first landing's slow check.
         */
        const release = join(
          fixture.path,
          'first-check-release',
        );
        /**
         The first landing, whose checks wait on the release file.
         */
        const first = runLanding({
          fixture,
          input: JSON.stringify({
            find: 'overlap-first',
            subject: 'feat(example): merge overlap first',
            body: 'Its checks wait on an event.',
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
        /**
         The second landing, which must merge while the first landing's checks still wait.
         */
        const second = runLanding({
          fixture,
          input: JSON.stringify({
            find: 'overlap-second',
            subject: 'feat(example): merge overlap second',
            body: 'It merges while the first landing checks.',
            checks: ['fast:test',],
            close: {},
            note: {},
            leave: [],
          },),
        },);
        /**
         Whether the second landing ended while the first landing's check still waits.
         */
        const race = await Promise.race([
          second.then(function ended(result,) {
            return { ended: true, result, };
          },),
          wait(STARTED_MILLISECONDS,)
            .then(function waited() {
              return { ended: false, result: undefined, };
            },),
        ],);
        await writeFile(
          release,
          'release\n',
        );
        const [firstRan, secondRan,] = await Promise.all([
          first,
          second,
        ],);
        expect(race.ended,).toBe(true,);
        expect(secondRan.status,).toBe(0,);
        expect(secondRan.stdout,).toContain('LANDED feat/overlap-second');
        expect(firstRan.status,).toBe(0,);
        expect(firstRan.stdout,).toContain('LANDED feat/overlap-first');
        /**
         Main's subjects, which hold both merged branches.
         */
        const subjects = await gitIn({
          fixture,
          words: ['log', '--format=%s', 'main',],
          folder: fixture.repo,
        },);
        expect(subjects.stdout,).toContain('feat(example): merge overlap first');
        expect(subjects.stdout,).toContain('feat(example): merge overlap second');
      },
    },),
    it({
      name: 'hands independent checks to one Pants call and runs a needed build before the checks that read it',
      fn: async () => {
        await using fixture = await makeFixture();
        await Promise.all([
          {
            name: 'alpha',
            build: '',
            test: 'adhoc_tool(\n    name="test.unit",\n    runnable="//:node",\n    args=["-e", ""],\n    workdir=".",\n)\n',
          },
          {
            name: 'beta',
            build: 'adhoc_tool(\n    name="build",\n    execution_dependencies=[":sources"],\n)\n\n',
            test: 'adhoc_tool(\n    name="test.unit",\n    execution_dependencies=[":sources"],\n)\n',
          },
        ].map(async function writePackage({ name, build, test, },) {
          await mkdir(
            join(
              fixture.repo,
              'package',
              name,
            ),
            { recursive: true, },
          );
          await writeFile(
            join(
              fixture.repo,
              'package',
              name,
              'BUILD',
            ),
            `${build}${test}`,
          );
        },),);
        await gitIn({
          fixture,
          words: ['add', '--', 'package',],
          folder: fixture.repo,
        },);
        await gitIn({
          fixture,
          words: ['commit', '-q', '-m', 'add two packages for batched checks',],
          folder: fixture.repo,
        },);
        await addBranch({
          fixture,
          branch: 'feat/batched-checks',
          file: 'feature.txt',
          text: 'feature\n',
        },);
        /**
         What the landing answered with two independent checks and one inserted build.
         */
        const ran = await runLanding({
          fixture,
          input: JSON.stringify({
            find: 'batched-checks',
            subject: 'feat(example): merge a branch with batched checks',
            body: 'Independent checks share one Pants call; the build runs before them.',
            checks: ['alpha:test:unit', 'beta:test:unit',],
            close: {},
            note: {},
            leave: [],
          },),
        },);
        expect(ran.status,).toBe(0,);
        expect(ran.stdout,).toContain('LANDED feat/batched-checks');
        /**
         What the stand-ins logged, one line per Pants call.
         */
        const logged = await loggedBy({ fixture, },);
        const pantsCalls = logged.split('\n',)
          .filter(function isPants(line,) {
            return line.startsWith('pants ',);
          },);
        expect(pantsCalls,).toEqual([
          'pants --no-pantsd export-codegen //package/beta:build',
          'pants --no-pantsd export-codegen //package/alpha:test.unit //package/beta:test.unit //:check.files',
        ],);
      },
    },),
    it({
      name: 'names each check a red Pants wave failed and each that passed, and quotes only the failing check\'s own failing lines',
      timeout: 60_000,
      fn: async () => {
        await using fixture = await makeFixture();
        await Promise.all([
          'alpha',
          'beta',
        ].map(async function writePackage(name,) {
          await mkdir(
            join(
              fixture.repo,
              'package',
              name,
            ),
            { recursive: true, },
          );
          await writeFile(
            join(
              fixture.repo,
              'package',
              name,
              'BUILD',
            ),
            'adhoc_tool(\n    name="test.unit",\n    runnable="//:node",\n    args=["-e", ""],\n    workdir=".",\n)\n',
          );
        },),);
        await gitIn({
          fixture,
          words: ['add', '--', 'package',],
          folder: fixture.repo,
        },);
        await gitIn({
          fixture,
          words: ['commit', '-q', '-m', 'add two packages for a red wave',],
          folder: fixture.repo,
        },);
        await addBranch({
          fixture,
          branch: 'feat/red-wave',
          file: 'feature.txt',
          text: 'feature\n',
        },);
        /**
         The wave's output, copied from the shape of a real Pants 2.34 export-codegen wave (this run's scratch capture
         `keep/probe-pants-failure-capture-three.log`): a passing check's info line that holds `Error:` comes first, then the
         target lines and Pants' one ProcessExecutionFailure naming the failing target.
         */
        const waveOutput = join(fixture.path, 'pants-wave-output.txt',);
        await writeFile(
          waveOutput,
          [
            '16:23:48.28 [INFO] Using sandboxer socket path /run/user/1000/pants/x/sandboxer-1.sock',
            '16:23:48.28 [INFO] Starting: Running the `adhoc_tool` at package/alpha:test.unit',
            '16:23:48.28 [INFO] Starting: Running the `adhoc_tool` at package/beta:test.unit',
            '16:23:48.28 [INFO] Starting: Running the `adhoc_tool` at //:check.files',
            '16:23:48.29 [INFO] Completed: Running the `adhoc_tool` at package/beta:test.unit (0.1s)',
            '16:23:48.29 [INFO] Completed: Running the `adhoc_tool` at //:check.files (0.1s)',
            '16:23:48.29 [INFO] Completed: Running the `adhoc_tool` at package/alpha:test.unit (0.1s)',
            '16:23:48.29 [INFO] [info] [2026-12-20T21:09:25.182Z] [a passing suite] [PASS] a passing test whose log held an error: could not be read, so every file is kept: Error: an info line of a check that passed',
            '16:23:48.29 [ERROR] 1 Exception encountered:',
            '',
            'Engine traceback:',
            '  in `export-codegen` goal',
            '',
            "ProcessExecutionFailure: Process 'the `adhoc_tool` at package/alpha:test.unit' failed with exit code 1.",
            'stdout:',
            '[info] [2026-12-20T21:09:25.182Z] [a passing suite] [PASS] a passing test whose log held an error: could not be read, so every file is kept: Error: an info line of a check that passed',
            'stderr:',
            '[error] [2026-12-20T21:11:31.667Z] [the failing suite] [the failing test] [FAIL] (1.6s) AssertionError: the failing check\'s own detail',
            'Caused by: AssertionError: the failing check\'s own detail',
            'Error: test files failed: the failing summary',
            '',
          ].join('\n',),
        );
        /**
         The failing check's own output when Pants runs it alone, with the same passing info line before its failure.
         */
        const redOutput = join(fixture.path, 'pants-red-output.txt',);
        await writeFile(
          redOutput,
          [
            '16:24:48.28 [INFO] Starting: Running the `adhoc_tool` at package/alpha:test.unit',
            '16:24:48.29 [INFO] Completed: Running the `adhoc_tool` at package/alpha:test.unit (0.1s)',
            '16:24:48.29 [INFO] [info] [2026-12-20T21:09:25.182Z] [a passing suite] [PASS] a passing test whose log held an error: could not be read, so every file is kept: Error: an info line of a check that passed',
            '16:24:48.29 [ERROR] 1 Exception encountered:',
            '',
            'Engine traceback:',
            '  in `export-codegen` goal',
            '',
            "ProcessExecutionFailure: Process 'the `adhoc_tool` at package/alpha:test.unit' failed with exit code 1.",
            'stdout:',
            '[info] [2026-12-20T21:09:25.182Z] [a passing suite] [PASS] a passing test whose log held an error: could not be read, so every file is kept: Error: an info line of a check that passed',
            'stderr:',
            '[error] [2026-12-20T21:11:31.667Z] [the failing suite] [the failing test] [FAIL] (1.6s) AssertionError: the failing check\'s own detail',
            'Caused by: AssertionError: the failing check\'s own detail',
            'Error: test files failed: the failing summary',
            '',
          ].join('\n',),
        );
        /**
         What the landing answered with a red wave beating over three checks.
         */
        const ran = await runLanding({
          fixture,
          input: JSON.stringify({
            find: 'red-wave',
            subject: 'feat(example): merge a branch whose wave is red',
            body: 'One check of the wave failed and the others passed.',
            checks: ['alpha:test:unit', 'beta:test:unit',],
            close: {},
            note: {},
            leave: [],
          },),
          extra: {
            STAND_IN_RED_WAVE_TARGET: 'package/alpha:test.unit',
            STAND_IN_WAVE_OUTPUT: waveOutput,
            STAND_IN_RED_OUTPUT: redOutput,
          },
        },);
        expect(ran.status,).toBe(1,);
        expect(ran.stdout,).toContain('RED, no issue touched:',);
        expect(ran.stdout,).toContain('alpha:test:unit',);
        expect(ran.stdout,).toContain('beta:test:unit passed',);
        expect(ran.stdout,).toContain('//:check:files passed',);
        expect(ran.stdout,).toContain('alpha:test:unit FAILED',);
        expect(ran.stdout,).toContain('the failing check\'s own detail',);
        expect(ran.stdout,).not.toContain('an info line of a check that passed',);
        expect(ran.stdout,).toContain('run again on its own',);
        /**
         What the stand-in Pants logged, one line per call.
         */
        const logged = await loggedBy({ fixture, },);
        expect(logged,).toContain('pants --no-pantsd export-codegen //package/alpha:test.unit //package/beta:test.unit //:check.files',);
        expect(logged,).toContain('pants --no-pantsd export-codegen //package/alpha:test.unit\n',);
        expect(logged,).toContain('pants --no-pantsd export-codegen //package/beta:test.unit\n',);
        expect(logged,).toContain('pants --no-pantsd export-codegen //:check.files\n',);
      },
    },),
    it({
      name: 'refuses --line with no specification, naming the valid form before anything runs',
      fn: async () => {
        await using fixture = await makeFixture();
        /**
         What the command answered when --line named no specification.
         */
        const ran = await runLanding({
          fixture,
          args: ['--line',],
        },);
        expect(ran.status,).toBe(1,);
        expect(ran.stderr,).toContain('--line');
        expect(ran.stderr,).toContain('--line <spec.json>');
        expect(ran.stdout,).not.toContain('did not land');
      },
    },),
    it({
      name: 'exits non-zero for a line whose specification did not land',
      fn: async () => {
        await using fixture = await makeFixture();
        /**
         What the command answered for a specification file that is not there.
         */
        const ran = await runLanding({
          fixture,
          args: ['--line', 'missing-spec.json',],
        },);
        expect(ran.status,).toBe(1,);
        expect(ran.stdout,).toContain('missing-spec.json DID NOT LAND');
        expect(ran.stdout,).toContain('did not land: missing-spec.json');
      },
    },),
    it({
      name: 'carries a failed gh issue settlement into the landing status',
      fn: async () => {
        await using fixture = await makeFixture();
        await addBranch({
          fixture,
          branch: 'feat/failed-gh-settlement',
          file: 'feature.txt',
          text: 'feature\n',
        },);
        /**
         What the single landing answered when gh failed.
         */
        const single = await runLanding({
          fixture,
          input: JSON.stringify({
            find: 'failed-gh-settlement',
            subject: 'feat(example): merge the branch whose issue settlement fails',
            body: 'The branch lands and gh refuses its issue settlement.',
            checks: [],
            close: { 601: 'Should close here.', },
            note: { 602: 'Should be noted here.', },
            leave: [],
          },),
          extra: { STAND_IN_FAIL_GH: '1', },
        },);
        expect(single.status,).toBe(1,);
        expect(single.stdout,).toContain('close 601 exit 1');
        expect(single.stdout,).toContain('note 602 exit 1');
        expect(single.stdout,).toContain('ISSUE SETTLEMENT FAILED');
        expect(single.stdout,).not.toContain('LANDED feat/failed-gh-settlement');
      },
    },),
    it({
      name: 'exits non-zero for a line whose green landing failed its gh issue settlement',
      fn: async () => {
        await using fixture = await makeFixture();
        await addBranch({
          fixture,
          branch: 'feat/failed-gh-line',
          file: 'feature.txt',
          text: 'feature\n',
        },);
        /**
         The specification file's name inside the state folder.
         */
        const specification = 'failed-gh-line-spec.json';
        await writeFile(
          join(
            fixture.state,
            specification,
          ),
          JSON.stringify({
            find: 'failed-gh-line',
            subject: 'feat(example): merge the line branch whose gh settlement fails',
            body: 'The branch lands and gh refuses its issue settlement.',
            checks: [],
            close: { 603: 'Should close here.', },
            note: {},
            leave: [],
          },),
        );
        /**
         What the line command answered when gh failed.
         */
        const ran = await runLanding({
          fixture,
          args: ['--line', specification,],
          extra: { STAND_IN_FAIL_GH: '1', },
        },);
        expect(ran.status,).toBe(1,);
        expect(ran.stdout,).toContain(`${specification} LANDED, ISSUE SETTLEMENT FAILED`);
        expect(ran.stdout).toContain('landed on main with issue settlement failed');
      },
    },),
    it({
      name: 'runs one online pnpm install and then its checks when the checks worktree relink record failed for missing offline metadata',
      fn: async () => {
        await using fixture = await makeFixture();
        await addBranch({
          fixture,
          branch: 'feat/offline-metadata-recovery',
          file: 'feature.txt',
          text: 'feature\n',
        },);
        await writeGitQueuingFailedRelink({
          fixture,
          recordId: `relink-${'e'.repeat(40)}`,
        },);
        /**
         What the landing answered after the failed relink record.
         */
        const ran = await runLanding({
          fixture,
          input: JSON.stringify({
            find: 'offline-metadata-recovery',
            subject: 'feat(example): merge the branch whose relink record needs one online install',
            body: 'The landing runs the online install and then its checks.',
            checks: [],
            close: {},
            note: {},
            leave: [],
          },),
          extra: { STAND_IN_REAL_GIT: standingGitProgram, },
        },);
        expect(ran.status,).toBe(0,);
        expect(ran.stdout,).toContain('LANDED feat/offline-metadata-recovery');
        expect(ran.stdout,).toContain('//:check:files');
        /**
         What the stand-ins logged.
         */
        const logged = await loggedBy({ fixture, },);
        expect(logged,).toContain('pnpm install --frozen-lockfile',);
        expect(logged,).not.toContain('pnpm install --offline --frozen-lockfile',);
        expect(logged,).toContain('pants --no-pantsd export-codegen //:check.files',);
      },
    },),
    it({
      name: 'names the failed online install and exits non-zero when the checks still cannot run',
      fn: async () => {
        await using fixture = await makeFixture();
        await addBranch({
          fixture,
          branch: 'feat/offline-metadata-recovery-fails',
          file: 'feature.txt',
          text: 'feature\n',
        },);
        await writeGitQueuingFailedRelink({
          fixture,
          recordId: `relink-${'f'.repeat(40)}`,
        },);
        /**
         What the landing answered while the online install failed.
         */
        const ran = await runLanding({
          fixture,
          input: JSON.stringify({
            find: 'offline-metadata-recovery-fails',
            subject: 'feat(example): merge the branch whose online install fails',
            body: 'The landing names the failed online install and exits non-zero.',
            checks: [],
            close: {},
            note: {},
            leave: [],
          },),
          extra: {
            STAND_IN_REAL_GIT: standingGitProgram,
            STAND_IN_FAIL_PNPM: '1',
          },
        },);
        expect(ran.status,).toBe(1,);
        expect(ran.stdout,).toContain('CHECKS NOT RUN, no issue touched:');
        expect(ran.stdout,).toContain('pnpm install --frozen-lockfile could not relink the checks worktree');
        expect(ran.stdout,).not.toContain('LANDED feat/offline-metadata-recovery-fails');
        /**
         What the stand-ins logged.
         */
        const logged = await loggedBy({ fixture, },);
        expect(logged,).toContain('pnpm install --frozen-lockfile',);
        expect(logged,).not.toContain('pants ',);
      },
    },),
  ],
},);
