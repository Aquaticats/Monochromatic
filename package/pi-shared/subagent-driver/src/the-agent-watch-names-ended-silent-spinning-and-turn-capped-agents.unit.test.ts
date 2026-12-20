/**
 The agent watch command: the keys, handled and twin-name rules of an ended agent, the silent and spinning lines, and the turn-cap
 rule that sends an agent back once and leaves a second cap in a row for the coordinator.

 Every program is a stand-in on a `PATH` of the test's own, the service manager's listing is a file of the test's own, and the
 process records the spinning check reads are under the test's own temporary folder, so no unit of this machine is asked for
 anything and no folder of this machine's runs is read.

 @module
 */

import { execFile, } from 'node:child_process';
import {
  chmod,
  mkdir,
  mkdtemp,
  readFile,
  rm,
  symlink,
  utimes,
  writeFile,
} from 'node:fs/promises';
import { delimiter, dirname, join, } from 'node:path';
import { promisify, } from 'node:util';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  DEFAULT_STATE_FOLDER_IN_HOME,
  keyOfRunName,
} from '../dist/final/node/index.mjs';

/**
 Specialized promisified `execFile`, typed through Node's own adapter contract.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;
const execFileAsync = promisifyExecFile(execFile,);

/**
 Milliseconds in a minute, which a silent feed is dated behind the watch by.
 */
const MILLISECONDS_PER_MINUTE = 60_000;

/**
 The minutes a silent feed is dated behind the watch, past the twenty-minute bar.
 */
const SILENT_AGENT_MINUTES = 25;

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
  readonly processList: string;
  readonly processFolder: string;
  readonly worktrees: string;
  readonly refs: string;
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
 Makes a fixture folder with the stand-in programs, folders and listing files.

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
  const path = await mkdtemp(join(scratchRoot(), 'pi-agent-watch-',),);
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
  /**
   The folder holding the test's own process records.
   */
  const processFolder = join(
    path,
    'proc',
  );
  await Promise.all([
    mkdir(bins,),
    mkdir(runs,),
    mkdir(state,),
    mkdir(processFolder,),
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
  /**
   The file the stand-in `ps` prints.
   */
  const processList = join(
    path,
    'ps.txt',
  );
  await Promise.all([
    writeFile(units, ''),
    writeFile(processList, ''),
  ],);
  /**
   The file the stand-in `git worktree list` prints.
   */
  const worktrees = join(
    path,
    'worktrees.txt',
  );
  /**
   The file the stand-in `git for-each-ref` prints.
   */
  const refs = join(
    path,
    'refs.txt',
  );
  await Promise.all([
    writeFile(worktrees, ''),
    writeFile(refs, 'main\n'),
  ],);
  await writeProgram({
    folder: bins,
    name: 'systemctl',
    body: 'cat "$STAND_IN_UNITS_FILE"\nexit 0\n',
  },);
  await writeProgram({
    folder: bins,
    name: 'ps',
    body: 'cat "$STAND_IN_PS_FILE"\nexit 0\n',
  },);
  await writeProgram({
    folder: bins,
    name: 'systemd-run',
    body: `printf '%s\\n' "$*" >> "$STAND_IN_LOG"\nif [ -n "$STAND_IN_STDERR" ]; then printf '%s\\n' "$STAND_IN_STDERR" >&2; fi\nexit "\${STAND_IN_EXIT:-0}"\n`,
  },);
  await writeProgram({
    folder: bins,
    name: 'git',
    body: 'if [ "$3" = "worktree" ] && [ "$4" = "list" ]; then cat "$STAND_IN_WORKTREES"; exit 0; fi\nif [ "$3" = "for-each-ref" ]; then cat "$STAND_IN_REFS"; exit 0; fi\nexit 1\n',
  },);
  await writeProgram({
    folder: bins,
    name: 'launcher',
    body: 'if [ "$1" = "exec" ]; then printf "/usr/bin:/bin\\n"; exit 0; fi\nexit 1\n',
  },);
  return {
    path,
    bins,
    runs,
    state,
    checkout,
    log,
    units,
    processList,
    processFolder,
    worktrees,
    refs,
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

 @example
 ```ts
 await writeRun({ fixture, name: 'a-1', summary: { endReason: 'idle' }, });
 ```
 */
async function writeRun({
  fixture,
  name,
  summary,
}: {
  readonly fixture: Fixture;
  readonly name: string;
  readonly summary: unknown;
},): Promise<void> {
  /**
   The run's own folder.
   */
  const folder = join(
    fixture.runs,
    name,
  );
  await mkdir(folder, { recursive: true, },);
  await writeFile(
    join(folder, 'summary.json',),
    JSON.stringify(summary,),
  );
}

/**
 Runs the agent watch as a program.

 @param fixture - the fixture whose programs and folders it reads

 @param words - the command's own words

 @param environment - extra variables the stand-ins read

 @returns the status and both streams

 @example
 ```ts
 const ran = await runWatch({ fixture, words: ['--deadline-seconds=2', '--period-seconds=1'], });
 ```
 */
async function runWatch({
  fixture,
  words,
  environment = {},
  stateFolder = fixture.state,
}: {
  readonly fixture: Fixture;
  readonly words: readonly string[];
  readonly environment?: Readonly<Record<string, string>>;
  readonly stateFolder?: string;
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
      new URL('wait-for-ended-silent-or-spinning-agents.ts', import.meta.url,).pathname,
      `--state-folder=${stateFolder}`,
      `--runs-folder=${fixture.runs}`,
      `--checkout-folder=${fixture.checkout}`,
      ...words,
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
        STAND_IN_PS_FILE: fixture.processList,
        STAND_IN_WORKTREES: fixture.worktrees,
        STAND_IN_REFS: fixture.refs,
        PI_RUNS_PROCESS_FOLDER: fixture.processFolder,
        ...environment,
      },
      encoding: 'utf8',
      timeout: 30_000,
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
 Runs the send-back command as a program.

 @param fixture - the fixture whose programs and folders it reads

 @param words - the command's own words

 @returns the status and both streams

 @example
 ```ts
 const ran = await runSendBack({ fixture, words: ['--name=copy-route', '--run=2', '--turn-cap-continue'], });
 ```
 */
async function runSendBack({
  fixture,
  words,
}: {
  readonly fixture: Fixture;
  readonly words: readonly string[];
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
      },
      encoding: 'utf8',
      timeout: 30_000,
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
  name: 'wait-for-ended-silent-or-spinning-agents',
  children: [
    it({
      name: 'names the ended key and leaves out the handled key and the key a running unit holds',
      fn: async () => {
        await using fixture = await makeFixture();
        await writeFile(
          join(fixture.state, 'keys.txt',),
          'ended-agent\nhandled-agent\nalive-agent\n',
        );
        await writeFile(
          join(fixture.state, 'handled.txt',),
          'handled-agent\n',
        );
        await writeFile(
          fixture.units,
          'pi-alive-agent.service loaded active running a unit\n',
        );
        /**
         What the watch printed.
         */
        const ran = await runWatch({
          fixture,
          words: ['--deadline-seconds=5', '--period-seconds=1'],
        },);
        expect(ran.status,).toBe(0,);
        /**
         The one line the watch printed for the ended agent.
         */
        const line = ran.stdout.trim();
        expect(line.startsWith('ENDED ended-agent '),).toBe(true,);
        expect(line,).toContain('T');
        expect(line,).toContain(':');
        expect(ran.stdout,).not.toContain('handled-agent',);
        expect(ran.stdout,).not.toContain('alive-agent',);
      },
    },),
    it({
      name: 'reports the end of a later run of a name whose earlier run a handled entry named',
      fn: async () => {
        await using fixture = await makeFixture();
        /**
         The run name, longer than a key, whose first run was handled and whose second run ended.
         */
        const name = 'a-run-name-longer-than-forty-characters-for-reuse';
        /**
         The key the session's keys file names the run by.
         */
        const key = keyOfRunName({ name, },);
        await writeFile(
          join(fixture.state, 'keys.txt',),
          `${key}\n`,
        );
        await writeRun({
          fixture,
          name: `${name}-1`,
          summary: { endReason: 'idle', turns: 10, },
        },);
        await writeFile(
          join(fixture.state, 'handled.txt',),
          `${key}\t${name}-1\n`,
        );
        /**
         What the watch printed for the handled first run.
         */
        const first = await runWatch({
          fixture,
          words: ['--deadline-seconds=1', '--period-seconds=1'],
        },);
        expect(first.status,).toBe(1,);
        expect(first.stdout,).not.toContain(`ENDED ${key} `,);
        expect(first.stdout,).toContain('DEADLINE passed, every code round still runs',);
        await writeRun({
          fixture,
          name: `${name}-2`,
          summary: { endReason: 'idle', turns: 5, },
        },);
        /**
         What the watch printed when the second run ended.
         */
        const second = await runWatch({
          fixture,
          words: ['--deadline-seconds=5', '--period-seconds=1'],
        },);
        expect(second.status,).toBe(0,);
        expect(second.stdout,).toContain(`ENDED ${key} `,);
      },
    },),
    it({
      name: 'reports the new end of an agent that was handled and then sent back without a named state folder',
      fn: async () => {
        await using fixture = await makeFixture();
        /**
         The run name whose key the session handled and then sent back.
         */
        const name = 'copy-route';
        /**
         The key the session's state files name the run by.
         */
        const key = keyOfRunName({ name, },);
        /**
         The session's default state folder under the fixture's home.
         */
        const stateFolder = join(
          fixture.path,
          ...DEFAULT_STATE_FOLDER_IN_HOME,
        );
        await mkdir(stateFolder, { recursive: true, },);
        await Promise.all([
          writeFile(join(stateFolder, 'keys.txt',), `${key}\n`,),
          writeFile(join(stateFolder, 'handled.txt',), `${key}\n`,),
          writeFile(join(stateFolder, 'ended-and-not-merged-yet.txt',), `${key}\n`,),
        ],);
        await writeRun({
          fixture,
          name: `${name}-1`,
          summary: {
            endReason: 'idle',
            turns: 10,
            sessionStats: { sessionFile: '/sessions/copy-route-1.jsonl', },
          },
        },);
        await writeFile(
          fixture.worktrees,
          `${fixture.checkout}/.claude/worktrees/pi-${name} abc1234 [feat/${name}]\n`,
        );
        /**
         The brief the send-back carries.
         */
        const brief = join(fixture.path, 'continue.md',);
        await writeFile(brief, '# Continue\n\nFinish the work.\n',);
        /**
         What the send-back command answered without a named state folder.
         */
        const sent = await runSendBack({
          fixture,
          words: [
            `--name=${name}`,
            '--run=2',
            `--brief=${brief}`,
          ],
        },);
        expect(sent.status,).toBe(0,);
        expect(sent.stdout,).toContain('exit 0',);
        await writeRun({
          fixture,
          name: `${name}-2`,
          summary: { endReason: 'idle', turns: 5, },
        },);
        /**
         What the watch printed when the sent-back run ended.
         */
        const ran = await runWatch({
          fixture,
          stateFolder,
          words: ['--deadline-seconds=5', '--period-seconds=1'],
        },);
        expect(ran.status,).toBe(0,);
        /**
         The watch's lines that name the ended key.
         */
        const ended = ran.stdout.split('\n',)
          .filter(function namesTheKey(line,) {
            return line.startsWith(`ENDED ${key} `,);
          },);
        expect(ended,).toHaveLength(1,);
        expect((await readFile(join(stateFolder, 'handled.txt',), 'utf8',)).trim(),).toBe('',);
        expect((await readFile(join(stateFolder, 'ended-and-not-merged-yet.txt',), 'utf8',)).trim(),).toBe('',);
      },
    },),
    it({
      name: 'names a silent agent once in forty minutes, and prints the deadline line while nothing else fires',
      fn: async () => {
        await using fixture = await makeFixture();
        await writeFile(
          fixture.units,
          'pi-silent-agent.service loaded active running a unit\n',
        );
        /**
         The silent agent's run folder.
         */
        const runFolder = join(
          fixture.runs,
          'silent-agent-1',
        );
        await mkdir(runFolder, { recursive: true, },);
        /**
         The silent agent's feed.
         */
        const feed = join(
          runFolder,
          'feed.jsonl',
        );
        await writeFile(feed, '{}\n',);
        /**
         When the feed was last written, past the twenty-minute bar.
         */
        const older = new Date(Date.now() - (SILENT_AGENT_MINUTES * MILLISECONDS_PER_MINUTE),);
        await utimes(
          feed,
          older,
          older,
        );
        /**
         What the first look printed.
         */
        const first = await runWatch({
          fixture,
          words: ['--deadline-seconds=5', '--period-seconds=1'],
        },);
        expect(first.status,).toBe(0,);
        expect(first.stdout,).toContain(`SILENT ${String(SILENT_AGENT_MINUTES,)} min silent-agent: read its open command and end it when it does nothing`,);
        /**
         What the told state file holds.
         */
        const told: unknown = JSON.parse(await readFile(
          join(fixture.state, 'silent-told.json',),
          'utf8',
        ),);
        expect(told,).toHaveProperty('silent-agent',);
        /**
         What a second run inside the forty minutes prints.
         */
        const second = await runWatch({
          fixture,
          words: ['--deadline-seconds=1', '--period-seconds=1'],
        },);
        expect(second.status,).toBe(1,);
        expect(second.stdout,).not.toContain('SILENT',);
        expect(second.stdout,).toContain('DEADLINE passed, every code round still runs');
      },
    },),
    it({
      name: 'ends non-zero with one plain last line naming an unreadable state file, never with a stack trace',
      timeout: 30_000,
      fn: async () => {
        await using fixture = await makeFixture();
        /**
         The state file the watch cannot read.
         */
        const keys = join(fixture.state, 'keys.txt',);
        await writeFile(keys, 'ended-agent\n',);
        await chmod(keys, 0o000,);
        /**
         What the watch printed when every look of its state file failed.
         */
        const ran = await runWatch({
          fixture,
          words: ['--deadline-seconds=1', '--period-seconds=1'],
        },);
        expect(ran.status,).toBe(1,);
        expect(ran.stdout,).not.toContain('at file://',);
        expect(ran.stderr,).not.toContain('Node.js',);
        expect(ran.stderr,).not.toContain(' at ',);
        /**
         The lines the watch printed, without the empty one after the last break.
         */
        const lines = ran.stdout.trim()
          .split('\n',);
        expect(lines.at(-1),).toContain('keys.txt',);
        expect(lines.at(-1),).toContain('could not be read',);
        expect(lines.length,).toBeGreaterThan(1,);
      },
    },),
    it({
      name: 'names a spinning program in a run worktree once and keeps its average',
      fn: async () => {
        await using fixture = await makeFixture();
        /**
         The process number the stand-in `ps` names.
         */
        const pid = 12_345;
        await writeFile(
          fixture.processList,
          ` ${String(pid,)} 900 1800 node\n`,
        );
        /**
         The process's own record folder.
         */
        const record = join(
          fixture.processFolder,
          String(pid,),
        );
        await mkdir(record, { recursive: true, },);
        await symlink(
          '/work/repository/.claude/worktrees/pi-spin-agent/subfolder',
          join(record, 'cwd',),
        );
        /**
         What the watch printed.
         */
        const ran = await runWatch({
          fixture,
          words: ['--deadline-seconds=5', '--period-seconds=1'],
        },);
        expect(ran.status,).toBe(0,);
        expect(ran.stdout,).toContain('SPINNING 15 min, 2.0 processors: 12345 node in pi-spin-agent/subfolder: read its command and end it when it cannot finish',);
        /**
         What the spinning-told state file holds.
         */
        const told: unknown = JSON.parse(await readFile(
          join(fixture.state, 'spinning-told.json',),
          'utf8',
        ),);
        expect(told,).toEqual([`${String(pid,)} node`,],);
      },
    },),
    it({
      name: 'names a twin whose key runs for another, and leaves out the twin a running unit holds and the twin handled',
      fn: async () => {
        await using fixture = await makeFixture();
        /**
         A name prefix longer than the forty characters of a key.
         */
        const common = 'this-is-a-long-run-name-that-goes-past-forty-characters';
        /**
         The three runs sharing the key of their first forty characters.
         */
        const running = `${common}-one`;
        const ended = `${common}-two`;
        const handled = `${common}-three`;
        /**
         The key the session's keys file holds.
         */
        const key = common.slice(0, 40,);
        await writeFile(
          join(fixture.state, 'keys.txt',),
          `${key}\n`,
        );
        await writeFile(
          join(fixture.state, 'handled.txt',),
          `${handled}\n`,
        );
        await writeFile(
          fixture.units,
          `pi-${running}.service loaded active running a unit\n`,
        );
        await Promise.all([
          writeRun({ fixture, name: `${running}-1`, summary: { endReason: 'idle', turns: 10, }, },),
          writeRun({ fixture, name: `${ended}-1`, summary: { endReason: 'idle', turns: 10, }, },),
          writeRun({ fixture, name: `${handled}-1`, summary: { endReason: 'idle', turns: 10, }, },),
        ],);
        /**
         What the watch printed.
         */
        const ran = await runWatch({
          fixture,
          words: ['--deadline-seconds=5', '--period-seconds=1'],
        },);
        expect(ran.status,).toBe(0,);
        expect(ran.stdout,).toContain(`ENDED ${ended} `);
        expect(ran.stdout,).not.toContain(running,);
        expect(ran.stdout,).not.toContain(handled,);
      },
    },),
    it({
      name: 'sends an agent whose newest attempt ended on its turn cap back once, and leaves a second cap in a row for the coordinator',
      fn: async () => {
        await using fixture = await makeFixture();
        await writeFile(
          join(fixture.state, 'keys.txt',),
          'cap-agent\n',
        );
        await writeRun({
          fixture,
          name: 'cap-agent-1',
          summary: {
            endReason: 'turn-cap',
            turns: 10,
            sessionStats: { sessionFile: '/sessions/cap-agent-1.jsonl', },
          },
        },);
        await writeFile(
          fixture.worktrees,
          `${fixture.checkout}/.claude/worktrees/pi-cap-agent abc1234 [feat/cap-agent]\n`,
        );
        /**
         What the first run of the watch printed.
         */
        const first = await runWatch({
          fixture,
          words: ['--deadline-seconds=10', '--period-seconds=1'],
        },);
        expect(first.status,).toBe(0,);
        /**
         The line the watch printed when it sent the agent back on its turn cap.
         */
        const sentBack = first.stdout.split(
          '\n',
        )
          .find(function isTheSendBackLine(line,) {
            return line.startsWith('SENT BACK ON TURN CAP cap-agent as run 2 ');
          },);
        expect(sentBack,).toBeDefined();
        expect(sentBack,).toContain('T');
        expect(first.stdout,).toContain('ENDED cap-agent ');
        /**
         The launch units the manager was asked for.
         */
        const calls = await loggedLaunchCalls({ fixture, },);
        expect(calls,).toHaveLength(1,);
        expect(calls[0],).toContain('--unit=launch-cap-agent-2',);
        expect(calls[0],).toContain('--session=/sessions/cap-agent-1.jsonl',);
        /**
         What the sent-back state file holds.
         */
        const sent: unknown = JSON.parse(await readFile(
          join(fixture.state, 'sent-back-on-turn-cap.json',),
          'utf8',
        ),);
        expect(sent,).toEqual({ 'cap-agent': 1, },);
        await writeRun({
          fixture,
          name: 'cap-agent-2',
          summary: { endReason: 'turn-cap', turns: 5, },
        },);
        /**
         What the second run of the watch printed.
         */
        const second = await runWatch({
          fixture,
          words: ['--deadline-seconds=5', '--period-seconds=1'],
        },);
        expect(second.status,).toBe(0,);
        expect(second.stdout,).toContain('ENDED cap-agent ');
        expect(await loggedLaunchCalls({ fixture, },),).toHaveLength(1,);
      },
    },),
    it({
      name: 'names a send-back that failed and leaves the agent for the coordinator',
      fn: async () => {
        await using fixture = await makeFixture();
        await writeFile(
          join(fixture.state, 'keys.txt',),
          'cap-agent\n',
        );
        await writeRun({
          fixture,
          name: 'cap-agent-1',
          summary: {
            endReason: 'turn-cap',
            turns: 10,
            sessionStats: { sessionFile: '/sessions/cap-agent-1.jsonl', },
          },
        },);
        await writeFile(
          fixture.worktrees,
          `${fixture.checkout}/.claude/worktrees/pi-cap-agent abc1234 [feat/cap-agent]\n`,
        );
        /**
         What the watch printed when the manager refused the launch unit.
         */
        const ran = await runWatch({
          fixture,
          words: ['--deadline-seconds=5', '--period-seconds=1'],
          environment: {
            STAND_IN_EXIT: '1',
            STAND_IN_STDERR: 'the stand-in refused the unit',
          },
        },);
        expect(ran.status,).toBe(0,);
        expect(ran.stdout,).toContain('TURN-CAP SEND-BACK FAILED cap-agent',);
        expect(ran.stdout,).toContain('ENDED cap-agent ');
        expect(ran.stdout,).toContain('the stand-in refused the unit',);
        /**
         Whether the sent-back state file was written.
         */
        const sentFile = join(
          fixture.state,
          'sent-back-on-turn-cap.json',
        );
        let exists = true;
        try {
          await readFile(sentFile,);
        }
        catch (_error: unknown) {
          exists = false;
        }
        expect(exists,).toBe(false,);
      },
    },),
  ],
},);
