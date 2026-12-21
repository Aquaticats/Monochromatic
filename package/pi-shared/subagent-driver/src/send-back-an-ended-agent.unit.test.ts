/**
 The send-back command: it sizes the turn cap from the last seven days of finished runs, writes the whole brief beside the brief it
 was made from, asks the manager for the launch unit with the newest attempt's session file, and clears the run's key from the
 state files.

 Every program is a stand-in on a `PATH` of the test's own and every folder is the test's own, so no unit of this machine is asked
 for anything and no folder of this machine's runs is read.

 @module
 */

import { execFile, } from 'node:child_process';
import {
  access,
  chmod,
  mkdir,
  mkdtemp,
  readFile,
  rm,
  utimes,
  writeFile,
} from 'node:fs/promises';
import { delimiter, dirname, join, } from 'node:path';
import { setTimeout as wait, } from 'node:timers/promises';
import { promisify, } from 'node:util';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

/**
 Specialized promisified `execFile`, typed through Node's own adapter contract.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;
const execFileAsync = promisifyExecFile(execFile,);

/**
 The secret value a stand-in's environment carries, which no line the command prints may hold.
 */
const STAND_IN_SECRET = 'stand-in-secret-value-123';

/**
 Milliseconds in a day, which an old summary is dated behind the seven-day window by.
 */
const MILLISECONDS_PER_DAY = 86_400_000;

/**
 The days an old summary is dated behind the window.
 */
const OLD_DAYS = 30;

/**
 A fixture folder the test throws away.
 */
type Fixture = {
  readonly path: string;
  readonly bins: string;
  readonly runs: string;
  readonly state: string;
  readonly checkout: string;
  readonly log: string;
  readonly units: string;
  readonly worktrees: string;
  readonly refs: string;
  readonly gitLog: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Writes one stand-in program.

 @param folder - the folder the program is written in

 @param name - the program's name

 @param body - the shell lines after the program's `#!/bin/sh` line

 @example
 ```ts
 await writeProgram({ folder: bins, name: 'ps', body: 'exit 0\n', },);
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
},): Promise<void> {
  /**
   The program's path.
   */
  const file = join(
    folder,
    name,
  );
  await writeFile(
    file,
    `#!/bin/sh\n${body}`,
  );
  await chmod(
    file,
    0o700,
  );
}

/**
 Makes a fixture folder with the stand-in programs, the runs folder, the state folder and a checkout marker.

 @returns the fixture and how to remove it

 @example
 ```ts
 await using fixture = await makeFixture();
 ```
 */
async function makeFixture(): Promise<Fixture> {
  /**
   The fixture folder.
   */
  const path = await mkdtemp(join(scratchRoot(), 'pi-send-back-',),);
  /**
   The folder of stand-in programs.
   */
  const bins = join(
    path,
    'bin',
  );
  /**
   The runs folder.
   */
  const runs = join(
    path,
    'runs',
  );
  /**
   The state folder.
   */
  const state = join(
    path,
    'state',
  );
  /**
   The checkout marker.
   */
  const checkout = join(
    path,
    'checkout',
  );
  await Promise.all([
    mkdir(bins,),
    mkdir(runs,),
    mkdir(state,),
    mkdir(join(checkout, '.git',), { recursive: true, },),
  ],);
  /**
   The file the stand-in `systemd-run` logs its words into.
   */
  const log = join(
    path,
    'systemd-run.log',
  );
  /**
   The file the stand-in `systemctl` prints.
   */
  const units = join(
    path,
    'units.txt',
  );
  await writeFile(
    units,
    '',
  );
  /**
   The file the stand-in `git worktree list` prints.
   */
  const worktrees = join(
    path,
    'worktrees.txt',
  );
  await writeFile(
    worktrees,
    `${checkout}/.claude/worktrees/pi-copy-route abc1234 [feat/copy-route]\n`,
  );
  /**
   The file the stand-in `git for-each-ref` prints.
   */
  const refs = join(
    path,
    'refs.txt',
  );
  await writeFile(
    refs,
    'main\nfeat/copy-route\n',
  );
  /**
   The file the stand-in `git` logs its words into.
   */
  const gitLog = join(
    path,
    'git.log',
  );
  await writeFile(
    gitLog,
    '',
  );
  await writeProgram({
    folder: bins,
    name: 'systemd-run',
    body: `printf '%s\\n' "$*" >> "$STAND_IN_LOG"\nif [ -n "$STAND_IN_STDERR" ]; then printf '%s\\n' "$STAND_IN_STDERR" >&2; fi\nexit "\${STAND_IN_EXIT:-0}"\n`,
  },);
  await writeProgram({
    folder: bins,
    name: 'git',
    body: [
      String.raw`printf '%s\n' "$*" >> "$STAND_IN_GIT_LOG"`,
      'if [ "$1" = "-C" ]; then shift 2; fi',
      'if [ "$1" = "worktree" ] && [ "$2" = "list" ]; then',
      '  if [ "$3" = "--porcelain" ]; then cat "$STAND_IN_WORKTREES.porcelain"; else cat "$STAND_IN_WORKTREES"; fi',
      '  exit 0',
      'fi',
      'if [ "$1" = "for-each-ref" ]; then cat "$STAND_IN_REFS"; exit 0; fi',
      'if [ "$1" = "worktree" ] && [ "$2" = "add" ]; then',
      '  if [ -n "$STAND_IN_ADD_NOTICE_SECONDS" ]; then',
      '    i=1',
      '    while [ "$i" -le "$STAND_IN_ADD_NOTICE_SECONDS" ]; do',
      '      sleep 1',
      '      if [ $((i % 2)) -eq 0 ]; then step="copying files, step B"; else step="copying files, step A"; fi',
      String.raw`      printf 'monochromatic-git-policy-cli: ${'`'}git worktree add${'`'} is still running after %s seconds; %s. Nothing here waits for another command to finish, so a step that lasts is working rather than stuck, and a step that fails names what failed.\n' "$i" "$step" >&2`,
      '      i=$((i + 1))',
      '    done',
      '  fi',
      '  if [ -n "$STAND_IN_ADD_SILENT_SECONDS" ]; then sleep "$STAND_IN_ADD_SILENT_SECONDS"; fi',
      String.raw`  if [ -n "$STAND_IN_ADD_ENDED_MARKER" ]; then printf "ended\n" > "$STAND_IN_ADD_ENDED_MARKER"; fi`,
      String.raw`  printf "%s abc1234 [%s] locked\n" "$3" "$4" >> "$STAND_IN_WORKTREES"`,
      '  branch="$4"',
      '  if [ -n "$STAND_IN_OTHER_BRANCH" ]; then branch="$STAND_IN_OTHER_BRANCH"; fi',
      String.raw`  printf "worktree %s\nbranch refs/heads/%s\nlocked managed clone\n\n" "$3" "$branch" > "$STAND_IN_WORKTREES.porcelain"`,
      '  exit 0',
      'fi',
      'exit 1',
    ].join('\n',),
  },);
  await writeProgram({
    folder: bins,
    name: 'launcher',
    body: 'if [ "$1" = "exec" ]; then printf "/usr/bin:/bin\\n"; exit 0; fi\nexit 1\n',
  },);
  await writeProgram({
    folder: bins,
    name: 'systemctl',
    body: 'cat "$STAND_IN_UNITS_FILE"\nexit 0\n',
  },);
  await writeProgram({
    folder: bins,
    name: 'ps',
    body: 'exit 0\n',
  },);
  return {
    path,
    bins,
    runs,
    state,
    checkout,
    log,
    units,
    worktrees,
    refs,
    gitLog,
    async [Symbol.asyncDispose]() {
      await rm(path, { recursive: true, force: true, },);
    },
  };
}

/**
 Writes one finished run folder of the runs folder.

 @param fixture - the fixture whose runs folder takes the run

 @param name - the run folder's name

 @param summary - what the summary JSON holds

 @param mtime - when the summary was last written, when the test dates it

 @example
 ```ts
 await writeRun({ fixture, name: 'copy-route-1', summary: { endReason: 'idle', turns: 466 }, });
 ```
 */
async function writeRun({
  fixture,
  name,
  summary,
  mtime,
}: {
  readonly fixture: Fixture;
  readonly name: string;
  readonly summary: unknown;
  readonly mtime?: Date;
},): Promise<void> {
  /**
   The run's own folder.
   */
  const folder = join(
    fixture.runs,
    name,
  );
  await mkdir(folder, { recursive: true, },);
  /**
   The summary's file.
   */
  const file = join(
    folder,
    'summary.json',
  );
  await writeFile(
    file,
    JSON.stringify(summary,),
  );
  if (mtime !== undefined) {
    await utimes(
      file,
      mtime,
      mtime,
    );
  }
}

/**
 Runs the send-back command as a program.

 @param fixture - the fixture whose programs and folders it reads

 @param words - the command's own words

 @param environment - extra variables the stand-ins read

 @returns the status and both streams

 @example
 ```ts
 const ran = await runSendBack({ fixture, words: ['--name=copy-route', '--run=2', '--turn-cap-continue'], });
 ```
 */
async function runSendBack({
  fixture,
  words,
  environment = {},
}: {
  readonly fixture: Fixture;
  readonly words: readonly string[];
  readonly environment?: Readonly<Record<string, string>>;
}): Promise<{
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
}> {
  try {
    /**
     What the command printed.
     */
    const done = await execFileAsync(process.execPath, [
      new URL('send-back-an-ended-agent.ts', import.meta.url,).pathname,
      ...words,
      `--runs-folder=${fixture.runs}`,
      `--checkout-folder=${fixture.checkout}`,
      `--state-folder=${fixture.state}`,
    ], {
      cwd: fixture.path,
      env: {
        PATH: [
          fixture.bins,
          dirname(process.execPath,),
          '/usr/bin',
        ].join(delimiter,),
        HOME: fixture.path,
        DBUS_SESSION_BUS_ADDRESS: '',
        STAND_IN_LOG: fixture.log,
        STAND_IN_UNITS_FILE: fixture.units,
        STAND_IN_WORKTREES: fixture.worktrees,
        STAND_IN_REFS: fixture.refs,
        STAND_IN_GIT_LOG: fixture.gitLog,
        STAND_IN_SECRET,
        ...environment,
      },
      encoding: 'utf8',
      timeout: 120_000,
    },);
    return {
      status: 0,
      stdout: done.stdout,
      stderr: done.stderr,
    };
  }
  catch (caught) {
    /**
     What the failure carries.
     */
    const failure = caught as {
      readonly code?: unknown;
      readonly stdout?: unknown;
      readonly stderr?: unknown;
    };
    return {
      status: ((typeof failure.code) === 'number') ? failure.code : 1,
      stdout: ((typeof failure.stdout) === 'string') ? failure.stdout : '',
      stderr: ((typeof failure.stderr) === 'string') ? failure.stderr : '',
    };
  }
}

/**
 Says whether a path is there.

 @param path - the path to look for

 @returns whether it is there

 @example
 ```ts
 const there = await pathExists('/runs/a-1');
 ```
 */
async function pathExists(path: string,): Promise<boolean> {
  try {
    await access(path,);
    return true;
  }
  catch (_error: unknown) {
    return false;
  }
}

/**
 Reads the words the stand-in `systemd-run` logged, or none when it was never asked.

 @param fixture - the fixture whose log is read

 @returns one line per call

 @example
 ```ts
 const calls = await loggedLaunchCalls({ fixture });
 ```
 */
async function loggedLaunchCalls({ fixture, }: { readonly fixture: Fixture },): Promise<readonly string[]> {
  try {
    return (await readFile(
      fixture.log,
      'utf8',
    )).split(
      '\n',
    )
      .filter(function isACall(line,) {
        return line !== '';
      },);
  }
  catch (error) {
    if (((typeof error) !== 'object') || (error === null)) {
      throw error;
    }
    if ((!('code' in error)) || (error.code !== 'ENOENT')) {
      throw error;
    }
    return [];
  }
}

await describe({
  name: 'send-back-an-ended-agent',
  children: [
    it({
      name: 'sizes the turn cap from the last seven days, writes the whole brief, starts the launch unit with the newest session, and clears the key from the state files',
      fn: async () => {
        await using fixture = await makeFixture();
        /**
         The newest run, which finished by itself and used the longest turns of the week.
         */
        await writeRun({
          fixture,
          name: 'copy-route-1',
          summary: {
            endReason: 'idle',
            turns: 466,
            sessionStats: { sessionFile: '/sessions/copy-route-1.jsonl', },
          },
        },);
        /**
         An older finished run of the week.
         */
        await writeRun({
          fixture,
          name: 'other-agent-1',
          summary: { endReason: 'idle', turns: 120, },
        },);
        /**
         A run older than the window whose turns are left out.
         */
        await writeRun({
          fixture,
          name: 'ancient-agent-1',
          summary: { endReason: 'idle', turns: 10_000, },
          mtime: new Date(Date.now() - (OLD_DAYS * MILLISECONDS_PER_DAY),),
        },);
        /**
         A run that ended on its turn cap, whose turns are left out.
         */
        await writeRun({
          fixture,
          name: 'capped-agent-1',
          summary: { endReason: 'turn-cap', turns: 20_000, },
        },);
        await writeFile(
          join(fixture.state, 'handled.txt',),
          'some-other-key\ncopy-route\ncopy-route\tcopy-route-1\n',
        );
        await writeFile(
          join(fixture.state, 'ended-and-not-merged-yet.txt',),
          'copy-route\nanother-key\n',
        );
        /**
         The brief the whole brief is made from.
         */
        const briefFile = join(
          fixture.path,
          'continue-work.md',
        );
        await writeFile(
          briefFile,
          '# Continue the work\n\nFinish the task and write the report.\n',
        );
        /**
         What the command answered.
         */
        const ran = await runSendBack({
          fixture,
          words: [
            '--name=copy-route',
            '--run=2',
            `--brief=${briefFile}`,
          ],
        },);
        expect(ran.status,).toBe(0,);
        expect(ran.stdout.trim(),).toBe('sent back to feat/copy-route | turn cap 583 | exit 0',);
        /**
         The whole brief written beside the brief it was made from.
         */
        const whole = await readFile(
          join(
            fixture.path,
            'continue-work.whole.md',
          ),
          'utf8',
        );
        expect(whole.startsWith('# Continue the work\n\nRead these first, whole:',),).toBe(true,);
        expect(whole,).toContain('## The task\n\nFinish the task and write the report.');
        expect(whole,).toContain('stress-ng');
        expect(whole,).toContain('## Commits and report');
        /**
         The launch unit the manager was asked for.
         */
        const calls = await loggedLaunchCalls({ fixture, },);
        expect(calls,).toHaveLength(1,);
        /**
         The one launch unit's words.
         */
        const launch = calls[0] ?? '';
        expect(launch,).toContain('--unit=launch-copy-route-2',);
        expect(launch,).toContain('--slice=agent-work.slice',);
        expect(launch,).toContain('--expand-environment=no',);
        expect(launch,).toContain('--name=copy-route',);
        expect(launch,).toContain('--branch=feat/copy-route',);
        expect(launch,).toContain('--run=2',);
        expect(launch,).toContain('--session=/sessions/copy-route-1.jsonl',);
        expect(launch,).toContain('--turn-cap=583',);
        expect(launch,).toContain('--provider=rate-limit-fallback',);
        expect(launch,).toContain('--model=writer',);
        expect(launch,).toContain(join(
          fixture.path,
          'continue-work.whole.md',
        ),);
        expect(`sent back to feat/copy-route | turn cap 583 | exit 0${ran.stdout}`,).not.toContain(STAND_IN_SECRET,);
        /**
         The handled files after the send-back.
         */
        const handled = await readFile(
          join(fixture.state, 'handled.txt',),
          'utf8',
        );
        expect(handled,).toBe('some-other-key\n',);
        /**
         The not-yet-merged file after the send-back.
         */
        const left = await readFile(
          join(fixture.state, 'ended-and-not-merged-yet.txt',),
          'utf8',
        );
        expect(left,).toBe('another-key\n',);
      },
    },),
    it({
      name: 'keeps the fallback turn cap of 400 when the window holds no finished run, and sends the turn-cap continuation brief',
      fn: async () => {
        await using fixture = await makeFixture();
        await writeRun({
          fixture,
          name: 'copy-route-1',
          summary: {
            endReason: 'turn-cap',
            turns: 12,
            sessionStats: { sessionFile: '/sessions/capped.jsonl', },
          },
        },);
        /**
         What the command answered.
         */
        const ran = await runSendBack({
          fixture,
          words: [
            '--name=copy-route',
            '--run=2',
            '--turn-cap-continue',
          ],
        },);
        expect(ran.status,).toBe(0,);
        expect(ran.stdout,).toContain('turn cap 500',);
        expect(ran.stdout,).toContain('exit 0',);
        /**
         The whole continuation brief inside the state folder.
         */
        const whole = await readFile(
          join(fixture.state, 'turn-cap-continue.whole.md',),
          'utf8',
        );
        expect(whole,).toContain('# Your run reached its turn limit, continue');
        expect(whole,).toContain('Commit what stands now, by explicit paths.');
        expect(whole,).toContain('Read these first, whole:');
        /**
         The launch unit the manager was asked for.
         */
        const calls = await loggedLaunchCalls({ fixture, },);
        expect(calls,).toHaveLength(1,);
        expect(calls[0],).toContain('--turn-cap=500',);
        expect(calls[0],).toContain('--session=/sessions/capped.jsonl',);
      },
    },),
    it({
      name: 'falls back to a branch whose name holds the agent when no worktree line names it, and prints the failure of a launch that did not start',
      fn: async () => {
        await using fixture = await makeFixture();
        await writeFile(
          fixture.worktrees,
          '/repo/other-worktree abc1234 [feat/other]\n',
        );
        await writeRun({
          fixture,
          name: 'copy-route-1',
          summary: {
            endReason: 'idle',
            turns: 40,
            sessionStats: { sessionFile: '/sessions/a.jsonl', },
          },
        },);
        /**
         The brief the whole brief is made from.
         */
        const briefFile = join(
          fixture.path,
          'fix-it.txt',
        );
        await writeFile(
          briefFile,
          '# Fix it\n\nFix the defect.\n',
        );
        /**
         What the command answered when the manager refused the launch unit.
         */
        const ran = await runSendBack({
          fixture,
          words: [
            '--name=copy-route',
            '--run=2',
            `--brief=${briefFile}`,
          ],
          environment: {
            STAND_IN_EXIT: '1',
            STAND_IN_STDERR: 'the stand-in refused the unit',
          },
        },);
        expect(ran.status,).toBe(1,);
        expect(ran.stdout,).toContain('sent back to feat/copy-route',);
        expect(ran.stdout,).toContain('exit 1 the stand-in refused the unit',);
        /**
         The whole brief written beside the non-Markdown brief.
         */
        const whole = await readFile(
          join(
            fixture.path,
            'fix-it.txt.whole.md',
          ),
          'utf8',
        );
        expect(whole,).toContain('# Fix it');
      },
    },),
    it({
      name: 'resumes the highest numbered attempt of the run and works without a state folder named on the command line',
      fn: async () => {
        await using fixture = await makeFixture();
        await writeRun({
          fixture,
          name: 'copy-route-1',
          summary: {
            endReason: 'idle',
            turns: 40,
            sessionStats: { sessionFile: '/sessions/older.jsonl', },
          },
        },);
        await writeRun({
          fixture,
          name: 'copy-route-2',
          summary: {
            endReason: 'idle',
            turns: 60,
            sessionStats: { sessionFile: '/sessions/newer.jsonl', },
          },
        },);
        /**
         What the command answered without a state folder.
         */
        const done = await execFileAsync(process.execPath, [
          new URL('send-back-an-ended-agent.ts', import.meta.url,).pathname,
          '--name=copy-route',
          '--run=3',
          '--turn-cap-continue',
          `--runs-folder=${fixture.runs}`,
          `--checkout-folder=${fixture.checkout}`,
        ], {
          cwd: fixture.path,
          encoding: 'utf8',
          timeout: 30_000,
          env: {
            PATH: [
              fixture.bins,
              dirname(process.execPath,),
              '/usr/bin',
            ].join(delimiter,),
            HOME: fixture.path,
            DBUS_SESSION_BUS_ADDRESS: '',
            STAND_IN_LOG: fixture.log,
            STAND_IN_UNITS_FILE: fixture.units,
            STAND_IN_WORKTREES: fixture.worktrees,
            STAND_IN_REFS: fixture.refs,
            STAND_IN_GIT_LOG: fixture.gitLog,
          },
        },);
        expect(done.stdout,).toContain('turn cap 75',);
        /**
         The launch unit the manager was asked for.
         */
        const calls = await loggedLaunchCalls({ fixture, },);
        expect(calls,).toHaveLength(1,);
        expect(calls[0],).toContain('--session=/sessions/newer.jsonl',);
        expect(calls[0],).toContain('--run=3',);
      },
    },),
    it({
      name: 'finds a branch from the brief record the state queue names and makes its missing worktree through git',
      fn: async () => {
        await using fixture = await makeFixture();
        const name = 'round-named-for-change';
        const branch = 'fix/something-else';
        const briefFolder = join(fixture.path, 'waiting-briefs', name,);
        await mkdir(briefFolder, { recursive: true, },);
        await writeFile(join(briefFolder, `${name}.branch`,), `${branch}\n`,);
        await writeFile(join(fixture.state, 'started.txt',), `${briefFolder}\n`,);
        await writeFile(fixture.worktrees, '/repo/other-worktree abc1234 [feat/other]\n',);
        await writeFile(fixture.refs, `main\n${branch}\n`,);
        await writeRun({
          fixture,
          name: `${name}-1`,
          summary: {
            endReason: 'idle',
            turns: 40,
            sessionStats: { sessionFile: '/sessions/recorded.jsonl', },
          },
        },);
        const ran = await runSendBack({
          fixture,
          words: [
            `--name=${name}`,
            '--run=2',
            '--turn-cap-continue',
          ],
        },);
        expect(ran.status,).toBe(0,);
        expect(ran.stdout,).toContain(`sent back to ${branch}`,);
        const gitCalls = await readFile(fixture.gitLog, 'utf8',);
        expect(gitCalls,).toContain(`worktree add ${fixture.checkout}/.claude/worktrees/pi-${name} ${branch}`,);
        const calls = await loggedLaunchCalls({ fixture, },);
        expect(calls[0],).toContain(`--branch=${branch}`,);
      },
    },),
    it({
      name: 'starts the requested branch when Git lists its newly added worktree as locked',
      fn: async () => {
        await using fixture = await makeFixture();
        const name = 'round-without-record';
        const branch = 'fix/explicit-change';
        await writeFile(fixture.worktrees, '/repo/other-worktree abc1234 [feat/other]\n',);
        await writeFile(fixture.refs, `main\n${branch}\n`,);
        await writeRun({
          fixture,
          name: `${name}-1`,
          summary: {
            endReason: 'idle',
            turns: 40,
            sessionStats: { sessionFile: '/sessions/explicit.jsonl', },
          },
        },);
        const ran = await runSendBack({
          fixture,
          words: [
            `--name=${name}`,
            '--run=2',
            '--turn-cap-continue',
            `--branch=${branch}`,
          ],
        },);
        expect(ran.status,).toBe(0,);
        expect(ran.stdout,).toContain(`sent back to ${branch}`,);
        const gitCalls = await readFile(fixture.gitLog, 'utf8',);
        expect(gitCalls,).toContain(`worktree add ${fixture.checkout}/.claude/worktrees/pi-${name} ${branch}`,);
        const calls = await loggedLaunchCalls({ fixture, },);
        expect(calls[0],).toContain(`--branch=${branch}`,);
      },
    },),
    it({
      name: 'leaves the agent stopped when the new locked worktree names another branch',
      fn: async () => {
        await using fixture = await makeFixture();
        await writeFile(fixture.worktrees, '',);
        await writeRun({
          fixture,
          name: 'copy-route-1',
          summary: {
            endReason: 'idle',
            turns: 40,
            sessionStats: { sessionFile: '/sessions/other-branch.jsonl', },
          },
        },);
        const ran = await runSendBack({
          fixture,
          words: [
            '--name=copy-route',
            '--run=2',
            '--turn-cap-continue',
          ],
          environment: { STAND_IN_OTHER_BRANCH: 'feat/copy-route-other', },
        },);
        expect(ran.status,).toBe(1,);
        expect(ran.stderr,).toContain('on feat/copy-route',);
        expect(await loggedLaunchCalls({ fixture, },),).toHaveLength(0,);
      },
    },),
    it({
      name: 'waits for a long worktree add that prints the wrapper notices and starts the agent in the same call',
      timeout: 120_000,
      fn: async () => {
        await using fixture = await makeFixture();
        await writeFile(fixture.worktrees, '/repo/other-worktree abc1234 [feat/other]\n',);
        await writeRun({
          fixture,
          name: 'copy-route-1',
          summary: {
            endReason: 'idle',
            turns: 40,
            sessionStats: { sessionFile: '/sessions/slow-add.jsonl', },
          },
        },);
        /**
         When the command was asked for the send-back.
         */
        const began = Date.now();
        /**
         What the command answered while the add printed notices for longer than thirty seconds.
         */
        const ran = await runSendBack({
          fixture,
          words: [
            '--name=copy-route',
            '--run=2',
            '--turn-cap-continue',
          ],
          environment: { STAND_IN_ADD_NOTICE_SECONDS: '31', },
        },);
        expect(ran.status,).toBe(0,);
        expect(ran.stdout,).toContain('sent back to feat/copy-route',);
        expect(Date.now() - began,).toBeGreaterThan(30_000,);
        /**
         The launch unit the manager was asked for.
         */
        const calls = await loggedLaunchCalls({ fixture, },);
        expect(calls,).toHaveLength(1,);
        expect(calls[0],).toContain('--session=/sessions/slow-add.jsonl',);
      },
    },),
    it({
      name: 'stops waiting for a silent worktree add at the wrapper window and leaves it running to its end instead of killing it',
      timeout: 120_000,
      fn: async () => {
        await using fixture = await makeFixture();
        await writeFile(fixture.worktrees, '/repo/other-worktree abc1234 [feat/other]\n',);
        await writeRun({
          fixture,
          name: 'copy-route-1',
          summary: {
            endReason: 'idle',
            turns: 40,
            sessionStats: { sessionFile: '/sessions/slow-silent.jsonl', },
          },
        },);
        /**
         The file the add writes only if it reaches its own end instead of being killed.
         */
        const marker = join(fixture.path, 'add-ended-marker',);
        /**
         What the command answered when the add stayed silent past the wrapper's window.
         */
        const ran = await runSendBack({
          fixture,
          words: [
            '--name=copy-route',
            '--run=2',
            '--turn-cap-continue',
          ],
          environment: {
            STAND_IN_ADD_SILENT_SECONDS: '31',
            STAND_IN_ADD_ENDED_MARKER: marker,
            CLI_GIT_CHILD_WAIT_SECONDS: '1',
          },
        },);
        expect(ran.status,).toBe(1,);
        expect(ran.stderr,).toContain('left the add running',);
        expect(ran.stderr.trim(),).not.toContain('\n',);
        /**
         When this test stops waiting for the add to write the marker.
         */
        const deadline = Date.now() + 45_000;
        /* oxlint-disable eslint/no-await-in-loop -- the add ends on its own schedule after the command stopped waiting, so this wait looks again until the marker is there or the bound passes. See doc/lint/sequential-awaits.md. */
        while (!await pathExists(marker,)) {
          if (Date.now() >= deadline) {
            break;
          }
          await wait(250,);
        }
        /* oxlint-enable eslint/no-await-in-loop */
        expect(await pathExists(marker,),).toBe(true,);
        expect(await loggedLaunchCalls({ fixture, },),).toHaveLength(0,);
      },
    },),
    it({
      name: 'resumes the newest attempt that has a session and says which newer attempt it skipped and why',
      fn: async () => {
        await using fixture = await makeFixture();
        await writeRun({
          fixture,
          name: 'copy-route-1',
          summary: {
            endReason: 'idle',
            turns: 40,
            sessionStats: { sessionFile: '/sessions/older.jsonl', },
          },
        },);
        /**
         The newer attempt whose start was refused before it ever wrote a summary.
         */
        const refused = join(fixture.runs, 'copy-route-2',);
        await mkdir(refused, { recursive: true, },);
        await writeFile(join(refused, 'refused-start.json',), '{"reason":"the worktree was refused"}\n',);
        /**
         What the command answered.
         */
        const ran = await runSendBack({
          fixture,
          words: [
            '--name=copy-route',
            '--run=3',
            '--turn-cap-continue',
          ],
        },);
        expect(ran.status,).toBe(0,);
        expect(ran.stderr,).toContain('copy-route-2',);
        expect(ran.stderr,).toContain('refused-start.json',);
        expect(ran.stderr.trim(),).not.toContain('\n',);
        /**
         The launch unit the manager was asked for.
         */
        const calls = await loggedLaunchCalls({ fixture, },);
        expect(calls,).toHaveLength(1,);
        expect(calls[0],).toContain('--session=/sessions/older.jsonl',);
      },
    },),
    it({
      name: 'ends with one plain line and no stack trace when no attempt of the name has a session',
      fn: async () => {
        await using fixture = await makeFixture();
        /**
         The only attempt of the name, which was refused before it started.
         */
        const refused = join(fixture.runs, 'copy-route-1',);
        await mkdir(refused, { recursive: true, },);
        await writeFile(join(refused, 'refused-start.json',), '{"reason":"the worktree was refused"}\n',);
        /**
         What the command answered.
         */
        const ran = await runSendBack({
          fixture,
          words: [
            '--name=copy-route',
            '--run=2',
            '--turn-cap-continue',
          ],
        },);
        expect(ran.status,).toBe(1,);
        expect(ran.stderr.trim(),).not.toContain('\n',);
        expect(ran.stderr,).toContain('copy-route');
        expect(ran.stderr,).toContain('copy-route-1');
        expect(ran.stderr,).not.toContain('Node.js',);
        expect(ran.stderr,).not.toContain('at file://',);
        expect(ran.stderr,).not.toContain('ENOENT',);
      },
    },),
    it({
      name: 'prints one plain line naming what it looked for and --branch when no branch can be found',
      fn: async () => {
        await using fixture = await makeFixture();
        const name = 'round-with-no-branch';
        await writeFile(fixture.worktrees, '/repo/other-worktree abc1234 [feat/other]\n',);
        await writeFile(fixture.refs, 'main\n',);
        await writeRun({
          fixture,
          name: `${name}-1`,
          summary: {
            endReason: 'idle',
            turns: 40,
            sessionStats: { sessionFile: '/sessions/missing.jsonl', },
          },
        },);
        const ran = await runSendBack({
          fixture,
          words: [
            `--name=${name}`,
            '--run=2',
            '--turn-cap-continue',
          ],
        },);
        expect(ran.status,).toBe(1,);
        expect(ran.stdout,).not.toContain('sent back to',);
        expect(ran.stderr.trim(),).not.toContain('\n',);
        expect(ran.stderr,).toContain('looked for the worktree',);
        expect(ran.stderr,).toContain(`${name}.branch`,);
        expect(ran.stderr,).toContain('git for-each-ref',);
        expect(ran.stderr,).toContain('--branch=<branch>',);
        expect(ran.stderr,).not.toContain('at file://',);
        expect(ran.stderr,).not.toContain('Node.js',);
      },
    },),
  ],
},);
