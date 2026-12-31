/**
 The shared list of GitHub runs: the writer asks GitHub through a stand-in `gh` on `PATH` and replaces one whole file, and the
 waiter reads that file, checks a completed run once with GitHub, ends with the run's outcome, and ends with its own status
 when the list stops being renewed or the deadline passes.

 Every folder, home and `PATH` here is the test's own, so no test reaches GitHub, starts a unit or reads the account's state
 folder.

 @module
 */

import {
  type ChildProcessWithoutNullStreams,
  execFile,
  spawn,
} from 'node:child_process';
import { once, } from 'node:events';
import {
  chmod,
  mkdir,
  mkdtemp,
  readFile,
  rm,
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
import {
  endProcessGroupAndWait,
  killProcessGroup,
} from './a-process-group-of-a-stopped-program-fixture.ts';

/**
 Specialized promisified `execFile`, typed through Node's own adapter contract.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;
const execFileAsync = promisifyExecFile(execFile,);

/**
 The writer command's source, which the test runs as a program.
 */
const KEEP_COMMAND = new URL('keep-the-list-of-github-runs.ts', import.meta.url,).pathname;

/**
 The waiter command's source, which the test runs as a program.
 */
const WAIT_COMMAND = new URL('wait-for-a-github-run.ts', import.meta.url,).pathname;

/**
 The header suffix every list carries after its timestamp.
 */
const HEADER_SUFFIX = '; id status conclusion | workflow | branch | commit | event | created | updated | attempt';

/**
 How many characters of the test commit's hexadecimal text the list keeps.
 */
const TEST_SHA_PREFIX_CHARACTERS = 11;

/**
 How long a wait that only ends a hang may take.

 Every wait on a started program ends when that program does the thing or ends, so this bound decides no outcome of a
 slow or a quick machine. Two seconds were too few for Node to start and ask once on a busy GitHub runner (run
 52646662920), and ten times the ordinary time is still far inside this.
 */
const HANG_BOUND_MILLISECONDS = 60_000;

/**
 The deadline a waiter command is given for its own run, in seconds, which only bounds a hang.
 */
const COMMAND_DEADLINE_SECONDS = 60;

/**
 When a waiter command that did not keep its own deadline is killed, in milliseconds.
 */
const COMMAND_KILL_MILLISECONDS = 2 * COMMAND_DEADLINE_SECONDS * 1_000;

/**
 The deadline of the wait whose subject is an absent list, in seconds: long enough for the stand-in writer start on a
 slow machine, and still a wait that ends by its own deadline.
 */
const ABSENT_LIST_DEADLINE_SECONDS = 5;

/**
 How long to wait between two looks at a condition or process group, in milliseconds.
 */
const LOOK_AGAIN_MILLISECONDS = 10;

/**
 The absence of a file's text, which a read of a file that is not there answers with.
 */
const NO_FILE_TEXT: unique symbol = Symbol('the runs list file holds no text at this path');

/**
 A fixture folder the test throws away.
 */
type Fixture = {
  readonly path: string;
  readonly bins: string;
  readonly home: string;
  readonly state: string;
  readonly list: string;
  readonly plan: string;
  readonly counts: string;
  readonly ghLog: string;
  readonly systemdRunPlan: string;
  readonly systemdRunLog: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 The writer process a test started and the streams it collects.
 */
type StartedWriter = {
  readonly child: ChildProcessWithoutNullStreams;
  readonly stdout: string[];
  readonly stderr: string[];
  readonly ended: Promise<Readonly<Record<string, unknown>>>;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 The stand-in `gh`: it serves one answer per call from the plan's route list and logs every call's arguments.

 Each route is `list` for the first page or the run's number for one run's ask. The last answer of a route is repeated once its
 list ends, so a writer that keeps asking sees a steady answer. A route the plan does not name fails loudly rather than
 answering as another route.

 @example
 ```ts
 await writeStandInGh({ folder: fixture.bins, });
 ```
 */
const STAND_IN_GH_BODY = [
  "const fs = require('node:fs');",
  "const path = require('node:path');",
  'const args = process.argv.slice(2);',
  `fs.appendFileSync(process.env.STAND_IN_GH_LOG, \`\${args.join(' ')}\\n\`);`,
  "const api = args[1] ?? '';",
  "const after = api.split('/actions/runs')[1] ?? '';",
  String.raw`const key = after.startsWith('/') ? after.slice(1).split(/[\/?]/)[0] : 'list';`,
  "const plan = JSON.parse(fs.readFileSync(process.env.STAND_IN_GH_PLAN, 'utf8'));",
  "const answers = key === 'list' ? plan.list : plan.runs?.[key];",
  'if (!Array.isArray(answers) || answers.length === 0) {',
  `  process.stderr.write(\`stand-in gh: no answer planned for \${api}\\n\`);`,
  '  process.exit(2);',
  '}',
  "const countFile = path.join(process.env.STAND_IN_GH_COUNTS, key);",
  'const count = fs.existsSync(countFile) ? Number(fs.readFileSync(countFile, \'utf8\')) : 0;',
  'fs.writeFileSync(countFile, String(count + 1));',
  'const answer = answers[Math.min(count, answers.length - 1)];',
  'if (answer.stderr) { process.stderr.write(answer.stderr); }',
  'if (answer.json !== undefined) { process.stdout.write(JSON.stringify(answer.json)); }',
  'else if (answer.stdout !== undefined) { process.stdout.write(answer.stdout); }',
  'process.exit(answer.status ?? 0);',
  '',
].join('\n');

/**
 Writes the stand-in `gh` as a Node program.

 @param folder - the folder the stand-in is written in

 @example
 ```ts
 await writeStandInGh({ folder: fixture.bins, });
 ```
 */
async function writeStandInGh({ folder, }: { readonly folder: string },): Promise<void> {
  /**
   The stand-in's path.
   */
  const file = join(
    folder,
    'gh',
  );
  await writeFile(
    file,
    `#!/usr/bin/env node\n${STAND_IN_GH_BODY}`,
  );
  await chmod(
    file,
    0o700,
  );
}

/**
 The stand-in `systemd-run`: it records its words, then plays the plan a test wrote: refuse, start the one unit under a lock, and
 write a renewed list when the start works. It never reaches a real user manager.

 @example
 ```ts
 await writeStandInSystemdRun({ folder: fixture.bins, });
 ```
 */
const STAND_IN_SYSTEMD_RUN_BODY = [
  "const fs = require('node:fs');",
  "const path = require('node:path');",
  "const args = process.argv.slice(2);",
  String.raw`fs.appendFileSync(process.env.STAND_IN_SYSTEMD_RUN_LOG, JSON.stringify(args) + '\n');`,
  "const plan = JSON.parse(fs.readFileSync(process.env.STAND_IN_SYSTEMD_RUN_PLAN, 'utf8'));",
  "const finish = () => {",
  "  if (plan.lock !== undefined) {",
  "    try { fs.mkdirSync(plan.lock); } catch (error) {",
  String.raw`      if (error.code === 'EEXIST') { process.stderr.write('Failed to start transient service unit: Unit keep-the-list-of-github-runs.service was already loaded or has a fragment file.\n'); process.exit(1); }`,
  "      throw error;",
  "    }",
  "  }",
  String.raw`  if (plan.startMarker !== undefined) { fs.appendFileSync(plan.startMarker, 'started\n'); }`,
  "  if (plan.refusal !== undefined) {",
  "    if (plan.updateListOnRefusal && plan.updateList !== undefined) { fs.mkdirSync(path.dirname(plan.updateList.file), { recursive: true }); fs.writeFileSync(plan.updateList.file, plan.updateList.text); }",
  "    process.stderr.write(plan.refusal); process.exit(plan.status ?? 1);",
  "  }",
  "  if (plan.updateList !== undefined) {",
  "    fs.mkdirSync(path.dirname(plan.updateList.file), { recursive: true });",
  "    fs.writeFileSync(plan.updateList.file, plan.updateList.text);",
  "  }",
  "  process.exit(0);",
  "};",
  "if (plan.delayMilliseconds !== undefined) { setTimeout(finish, plan.delayMilliseconds); } else { finish(); }",
  '',
].join('\n');

/**
 Writes the stand-in `systemd-run` as a Node program.

 @param folder - the folder the stand-in is written in

 @example
 ```ts
 await writeStandInSystemdRun({ folder: fixture.bins, });
 ```
 */
async function writeStandInSystemdRun({ folder, }: { readonly folder: string },): Promise<void> {
  /**
   The stand-in's path.
   */
  const file = join(
    folder,
    'systemd-run',
  );
  await writeFile(
    file,
    `#!/usr/bin/env node\n${STAND_IN_SYSTEMD_RUN_BODY}`,
  );
  await chmod(
    file,
    0o700,
  );
}

/**
 The stand-in `systemctl`: it answers the plan's `systemctl` state, inactive by default, so a refused start asks whether the
 writer unit stands already without reaching a real user manager.

 @example
 ```ts
 await writeStandInSystemctl({ folder: fixture.bins, });
 ```
 */
const STAND_IN_SYSTEMCTL_BODY = [
  "const fs = require('node:fs');",
  "const plan = JSON.parse(fs.readFileSync(process.env.STAND_IN_SYSTEMD_RUN_PLAN, 'utf8'));",
  "if (plan.listOnceTheWriterIsAskedAbout !== undefined) { fs.writeFileSync(plan.listOnceTheWriterIsAskedAbout.file, plan.listOnceTheWriterIsAskedAbout.text); }",
  String.raw`const answer = plan.systemctl ?? { stdout: 'inactive\n', status: 3 };`,
  "if (answer.stderr) { process.stderr.write(answer.stderr); }",
  "if (answer.stdout !== undefined) { process.stdout.write(answer.stdout); }",
  "process.exit(answer.status ?? 0);",
  '',
].join('\n');

/**
 Writes the stand-in `systemctl` as a Node program.

 @param folder - the folder the stand-in is written in

 @example
 ```ts
 await writeStandInSystemctl({ folder: fixture.bins, });
 ```
 */
async function writeStandInSystemctl({ folder, }: { readonly folder: string },): Promise<void> {
  /**
   The stand-in's path.
   */
  const file = join(
    folder,
    'systemctl',
  );
  await writeFile(
    file,
    `#!/usr/bin/env node\n${STAND_IN_SYSTEMCTL_BODY}`,
  );
  await chmod(
    file,
    0o700,
  );
}

/**
 Makes a fixture folder with its stand-in `gh`, its folders and empty plan.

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
  const path = await mkdtemp(join(scratchRoot(), 'pi-github-runs-',),);
  /**
   The folder of stand-in programs.
   */
  const bins = join(
    path,
    'bin',
  );
  /**
   The home folder the command is given.
   */
  const home = join(
    path,
    'home',
  );
  /**
   The user's state folder, given as `XDG_STATE_HOME`.
   */
  const state = join(
    path,
    'state',
  );
  /**
   The explicit list file most tests name.
   */
  const list = join(
    path,
    'shared',
    'runs.txt',
  );
  /**
   The plan the stand-in `gh` serves.
   */
  const plan = join(
    path,
    'gh-plan.json',
  );
  /**
   The folder of per-route call counts.
   */
  const counts = join(
    path,
    'gh-counts',
  );
  /**
   The file the stand-in `gh` logs its arguments into.
   */
  const ghLog = join(
    path,
    'gh.log',
  );
  /**
   The plan the stand-in `systemd-run` serves.
   */
  const systemdRunPlan = join(
    path,
    'systemd-run-plan.json',
  );
  /**
   The file the stand-in `systemd-run` logs its words into.
   */
  const systemdRunLog = join(
    path,
    'systemd-run.log',
  );
  await Promise.all([
    mkdir(bins,),
    mkdir(home,),
    mkdir(state,),
    mkdir(counts,),
  ],);
  await writeStandInGh({ folder: bins, },);
  await writeStandInSystemdRun({ folder: bins, },);
  await writeStandInSystemctl({ folder: bins, },);
  await writeFile(
    plan,
    JSON.stringify({ list: [], runs: {}, },),
  );
  await writeFile(
    ghLog,
    '',
  );
  await writeFile(
    systemdRunPlan,
    '{}',
  );
  await writeFile(
    systemdRunLog,
    '',
  );
  return {
    path,
    bins,
    home,
    state,
    list,
    plan,
    counts,
    ghLog,
    systemdRunPlan,
    systemdRunLog,
    async [Symbol.asyncDispose]() {
      await rm(path, { recursive: true, force: true, },);
    },
  };
}

/**
 Writes the answers the stand-in `gh` serves.

 @param fixture - the fixture whose stand-in serves them

 @param served - the answers by route

 @example
 ```ts
 await setPlan({ fixture, served: { list: [{ json: { workflow_runs: [] } }], runs: {} }, });
 ```
 */
async function setPlan({
  fixture,
  served,
}: {
  readonly fixture: Fixture;
  readonly served: {
    readonly list: readonly unknown[];
    readonly runs?: Readonly<Record<string, readonly unknown[]>>
  };
},): Promise<void> {
  await writeFile(
    fixture.plan,
    JSON.stringify({
      list: served.list,
      runs: served.runs ?? {},
    },),
  );
}

/**
 Forms one run GitHub's API answers.

 @param fields - the fields this test changes

 @returns the run

 @example
 ```ts
 const run = runOf({ id: 100, status: 'in_progress' });
 ```
 */
function runOf({
  id,
  status = 'in_progress',
  conclusion,
  name = 'push-checks',
  branch = 'main',
  sha = 'abcdef1234567890',
  event = 'push',
  attempt = 1,
}: {
  readonly id: number;
  readonly status?: string;
  readonly conclusion?: string;
  readonly name?: string;
  readonly branch?: string;
  readonly sha?: string;
  readonly event?: string;
  readonly attempt?: number;
},): Record<string, unknown> {
  return {
    id,
    status,
    ...((conclusion === undefined) ? {} : { conclusion, }),
    name,
    head_branch: branch,
    head_sha: sha,
    event,
    run_attempt: attempt,
    created_at: '2026-12-27T04:00:00Z',
    updated_at: '2026-12-27T04:01:00Z',
  };
}

/**
 Forms one run's expected line in the list.

 @param fields - the fields this test changes

 @returns the line

 @example
 ```ts
 const line = lineOf({ id: 100, status: 'completed', conclusion: 'success' });
 ```
 */
function lineOf({
  id,
  status = 'in_progress',
  conclusion,
  name = 'push-checks',
  branch = 'main',
  sha = 'abcdef1234567890',
  event = 'push',
  attempt = 1,
}: {
  readonly id: number;
  readonly status?: string;
  readonly conclusion?: string;
  readonly name?: string;
  readonly branch?: string;
  readonly sha?: string;
  readonly event?: string;
  readonly attempt?: number;
},): string {
  return `${String(id,)} ${status} ${conclusion ?? '-'} | ${name} | ${branch} | ${sha.slice(
    0,
    TEST_SHA_PREFIX_CHARACTERS,
  )} | ${event} | 2026-12-27T04:00:00Z | 2026-12-27T04:01:00Z | ${String(attempt,)}`;
}

/**
 Writes one list file directly, with the header's timestamp given.

 @param file - the file to write

 @param askedAt - when the list was written, as an ISO time

 @param lines - each run's line

 @example
 ```ts
 await writeList({ file: fixture.list, askedAt: new Date().toISOString(), lines: [], });
 ```
 */
async function writeList({
  file,
  askedAt,
  lines,
}: {
  readonly file: string;
  readonly askedAt: string;
  readonly lines: readonly string[];
},): Promise<void> {
  await mkdir(
    dirname(file,),
    { recursive: true, },
  );
  await writeFile(
    file,
    [
      `# asked ${askedAt}${HEADER_SUFFIX}`,
      ...lines,
      '',
    ].join('\n',),
  );
}

/**
 Reads a file, or answers {@link NO_FILE_TEXT} when it is not there.

 @param file - the file to read

 @returns its text, or {@link NO_FILE_TEXT} when it is missing

 @example
 ```ts
 const shown = await fileTextOrNothing(fixture.list);
 ```
 */
async function fileTextOrNothing(file: string,): Promise<string | typeof NO_FILE_TEXT> {
  try {
    return await readFile(
      file,
      { encoding: 'utf8', },
    );
  }
  catch (error) {
    if ((error as { readonly code?: unknown; }).code === 'ENOENT') {
      return NO_FILE_TEXT;
    }
    throw error;
  }
}

/**
 Reads a list file as text, or answers empty text when the file is not there yet.

 @param file - the file to read

 @returns its text, or empty text when the file is missing

 @example
 ```ts
 const shown = await shownListTextOf(fixture.list);
 ```
 */
async function shownListTextOf(file: string,): Promise<string> {
  /**
   The file's text, or the absence of the file.
   */
  const shown = await fileTextOrNothing(file,);
  return (shown === NO_FILE_TEXT) ? '' : shown;
}

/**
 The environment every command and stand-in of one fixture gets.

 @param fixture - the fixture whose folders and stand-in it names

 @returns the environment

 @example
 ```ts
 const environment = environmentOf(fixture);
 ```
 */
function environmentOf(fixture: Fixture,): Readonly<Record<string, string>> {
  return {
    PATH: [
      fixture.bins,
      dirname(process.execPath,),
      '/usr/bin',
      '/bin',
    ].join(delimiter,),
    HOME: fixture.home,
    XDG_STATE_HOME: fixture.state,
    TMPDIR: fixture.path,
    DBUS_SESSION_BUS_ADDRESS: '',
    STAND_IN_GH_PLAN: fixture.plan,
    STAND_IN_GH_COUNTS: fixture.counts,
    STAND_IN_GH_LOG: fixture.ghLog,
    STAND_IN_SYSTEMD_RUN_PLAN: fixture.systemdRunPlan,
    STAND_IN_SYSTEMD_RUN_LOG: fixture.systemdRunLog,
  };
}

/**
 Writes what the stand-in `systemd-run` plays and reads the words it logged.

 @param fixture - the fixture whose stand-in plays the plan

 @param plan - the refusal, lock, delay or renewed list the stand-in answers with

 @example
 ```ts
 await setSystemdRunPlan({ fixture, plan: { refusal: 'no manager\\n' }, });
 ```
 */
async function setSystemdRunPlan({
  fixture,
  plan,
}: {
  readonly fixture: Fixture;
  readonly plan: Readonly<Record<string, unknown>>;
},): Promise<void> {
  await writeFile(
    fixture.systemdRunPlan,
    JSON.stringify(plan,),
  );
}

/**
 Reads the words each `systemd-run` call logged.

 @param fixture - the fixture whose stand-in logged them

 @returns one array of words per call

 @example
 ```ts
 const calls = await systemdRunCallsOf(fixture);
 ```
 */
async function systemdRunCallsOf(fixture: Fixture,): Promise<readonly (readonly string[])[]> {
  /**
   The log's text.
   */
  const shown = await readFile(
    fixture.systemdRunLog,
    { encoding: 'utf8', },
  );
  return shown.split('\n',)
    .filter(function notEmpty(line,) {
      return line !== '';
    },)
    .map(function wordsIn(line,) {
      return JSON.parse(line,) as readonly string[];
    },);
}

/**
 Starts the writer command as a program and collects what it prints.

 @param fixture - the fixture its folders and stand-in come from

 @param words - the command's own words

 @returns the child, its collected streams and how to stop it

 @example
 ```ts
 const writer = startWriter({ fixture, words: ['--seconds-between-asks=0.02'], });
 ```
 */
function startWriter({
  fixture,
  words,
}: {
  readonly fixture: Fixture;
  readonly words: readonly string[];
},): StartedWriter {
  /**
   The writer process.
   */
  const child = spawn(
    process.execPath,
    [
      KEEP_COMMAND,
      ...words,
    ],
    {
      cwd: fixture.path,
      env: environmentOf(fixture,),
      // A group of its own, so stopping the writer also stops the `gh` it had just started, which would otherwise write
      // into the folder the test removes.
      detached: true,
    },
  );
  /**
   What it printed to standard output.
   */
  const stdout: string[] = [];
  /**
   What it printed to standard error.
   */
  const stderr: string[] = [];
  child.stdout.on('data', function take(chunk: Buffer) {
    stdout.push(String(chunk,),);
  },);
  child.stderr.on('data', function take(chunk: Buffer) {
    stderr.push(String(chunk,),);
  },);
  /**
   What the writer answered when it ended, which a wait for its work ends on.
   */
  const ended = new Promise<Readonly<Record<string, unknown>>>(function watchEnding(resolve,) {
    child.once('close', function closed(code, signal,) {
      resolve({
        status: code ?? (-1),
        signal: signal ?? '',
        stdout: stdout.join('',),
        stderr: stderr.join('',),
      },);
    },);
    child.once('error', function failed(error,) {
      resolve({ problem: String(error,), },);
    },);
  },);
  return {
    child,
    stdout,
    stderr,
    ended,
    async [Symbol.asyncDispose]() {
      const { pid, } = child;
      if (pid === undefined) {
        return;
      }
      if ((child.exitCode === null) && (child.signalCode === null)) {
        killProcessGroup({ pid, },);
        await once(
          child,
          'close',
        );
      }
      await endProcessGroupAndWait({ pid, },);
    },
  };
}

/**
 Runs the waiter command and answers its status and streams.

 @param fixture - the fixture its folders and environment come from

 @param words - the command's own words

 @returns its status and both streams

 @example
 ```ts
 const ran = await runWaiter({ fixture, words: ['--run=100', `--deadline-seconds=${String(COMMAND_DEADLINE_SECONDS,)}`], });
 ```
 */
async function runWaiter({
  fixture,
  words,
}: {
  readonly fixture: Fixture;
  readonly words: readonly string[];
},): Promise<{
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
}> {
  try {
    /**
     What the command printed.
     */
    const done = await execFileAsync(process.execPath, [
      WAIT_COMMAND,
      ...words,
    ], {
      cwd: fixture.path,
      env: environmentOf(fixture,),
      encoding: 'utf8',
      timeout: COMMAND_KILL_MILLISECONDS,
      killSignal: 'SIGKILL',
    },);
    return {
      status: 0,
      stdout: done.stdout,
      stderr: done.stderr,
    };
  }
  catch (caught) {
    /**
     What a command that exited non-zero carries.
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
 Reads how many times the wait asked GitHub for one run's current attempt and status.

 @param fixture - the fixture whose stand-in logged every call
 @param runId - the run the ask is about
 @returns the number of asks about this run
 */
async function runCheckCallCountOf({
  fixture,
  runId,
}: {
  readonly fixture: Fixture;
  readonly runId: number;
},): Promise<number> {
  /**
   The one call the wait makes about this run.
   */
  const line = `api repos/Aquaticats/Monochromatic/actions/runs/${String(runId,)}`;
  /**
   Every call the stand-in logged.
   */
  const log = await readFile(
    fixture.ghLog,
    { encoding: 'utf8', },
  );
  return log.split('\n',)
    .filter(function isCheck(call,) {
      return call === line;
    },)
    .length;
}

/**
 Waits for a condition to come true, and ends when the command that writes it ends first.

 The command has its own deadline, so this wait has none of its own: a machine that starts the command slowly makes the
 test slower and not red. The named bound only ends a command that neither does the thing nor ends.

 @param request - what to wait for, how to see it, the running command and the bound that only ends a hang

 @returns nothing once the condition came true

 @throws Error naming the condition when the command ended or the hang bound passed without it

 @example
 ```ts
 await waitUntil({ what: 'the list to show run 100', condition: async () => true, command: writer.ended });
 ```
 */
async function waitUntil({
  what,
  condition,
  command,
  timeoutMilliseconds = HANG_BOUND_MILLISECONDS,
}: {
  readonly what: string;
  readonly condition: () => Promise<boolean>;
  readonly command?: Promise<unknown>;
  readonly timeoutMilliseconds?: number;
},): Promise<void> {
  /**
   When the wait that only ends a hang must stop.
   */
  const deadline = Date.now() + timeoutMilliseconds;
  /* oxlint-disable eslint/no-await-in-loop -- one condition, a short pause, then the next look at a file the command writes. */
  for (;;) {
    /**
     What the command answered when it ended before the condition was true, or nothing while it runs.
     */
    const answer = (command === undefined)
      ? undefined
      : await Promise.race([command, wait(LOOK_AGAIN_MILLISECONDS,),],);
    if (await condition()) {
      return;
    }
    if (answer !== undefined) {
      throw new Error(`the command ended without ${what}: ${JSON.stringify(answer,)}`,);
    }
    if (Date.now() >= deadline) {
      throw new Error(`the test timed out waiting for ${what}`,);
    }
    await wait(LOOK_AGAIN_MILLISECONDS,);
  }
  /* oxlint-enable eslint/no-await-in-loop */
}

await describe({
  name: '',
  children: [
    describe({
      name: 'keep-the-list-of-github-runs',
      children: [
        it({
          name: 'asks GitHub for the newest runs and writes the shared list newest first in its form',
          fn: async () => {
            await using fixture = await makeFixture();
            await setPlan({
              fixture,
              served: {
                list: [{ json: { workflow_runs: [
                  runOf({ id: 100, status: 'in_progress', }),
                  runOf({
                    id: 200,
                    status: 'completed',
                    conclusion: 'success',
                  },),
                ], }, }],
              },
            },);
            /**
             The writer process.
             */
            await using writer = startWriter({
              fixture,
              words: [
                '--repository=owner/name',
                `--file=${fixture.list}`,
                '--seconds-between-asks=0.02',
              ],
            },);
            await waitUntil({
              what: 'the shared list to hold both runs',
              command: writer.ended,
              condition: async () => {
                /**
                 The file's text, when it is there.
                 */
                const shown = await fileTextOrNothing(fixture.list,);
                return (shown !== NO_FILE_TEXT) && shown.includes('200 completed success',);
              },
            },);
            /**
             The list's lines.
             */
            const shown = await shownListTextOf(fixture.list,);
            /**
             Every line of the list.
             */
            const lines = shown.split('\n',);
            /**
             The header's timestamp text.
             */
            const timestamp = lines[0]?.slice('# asked '.length, -HEADER_SUFFIX.length).trim() ?? '';
            expect(lines[0]?.endsWith(HEADER_SUFFIX,),).toBe(true,);
            expect(timestamp,).not.toBe('',);
            /**
             The header's timestamp as milliseconds.
             */
            const timestampMilliseconds = Date.parse(timestamp,);
            expect(Number.isFinite(timestampMilliseconds,),).toBe(true,);
            expect(lines[1],).toBe(lineOf({
              id: 200,
              status: 'completed',
              conclusion: 'success',
            },),);
            expect(lines[2],).toBe(lineOf({ id: 100, }),);
            expect(lines[3],).toBe('',);
            /**
             What the stand-in `gh` was asked.
             */
            const log = await readFile(
              fixture.ghLog,
              { encoding: 'utf8', },
            );
            expect(log,).toContain('api repos/owner/name/actions/runs?per_page=100\n',);
          },
        },),
        it({
          name: 'follows a run pushed off the first page until it ends',
          fn: async () => {
            await using fixture = await makeFixture();
            await setPlan({
              fixture,
              served: {
                list: [
                  { json: { workflow_runs: [
                    runOf({
                      id: 200,
                      status: 'completed',
                      conclusion: 'success',
                    },),
                    runOf({ id: 100, }),
                  ], }, },
                  { json: { workflow_runs: [
                    runOf({
                      id: 300,
                      status: 'completed',
                      conclusion: 'success',
                    },),
                    runOf({
                      id: 200,
                      status: 'completed',
                      conclusion: 'success',
                    },),
                  ], }, },
                ],
                runs: {
                  100: [{ json: runOf({
                    id: 100,
                    status: 'completed',
                    conclusion: 'success',
                  },), },],
                },
              },
            },);
            /**
             The writer process.
             */
            await using writer = startWriter({
              fixture,
              words: [
                `--file=${fixture.list}`,
                '--seconds-between-asks=0.02',
              ],
            },);
            await waitUntil({
              what: 'run 100 to be followed after it left the first page',
              command: writer.ended,
              condition: async () => {
                /**
                 The file's text, when it is there.
                 */
                const shown = await fileTextOrNothing(fixture.list,);
                return (shown !== NO_FILE_TEXT) && shown.includes(lineOf({
                  id: 100,
                  status: 'completed',
                  conclusion: 'success',
                },),);
              },
            },);
            /**
             The list's lines.
             */
            const shown = await shownListTextOf(fixture.list,);
            /**
             Every line of the list.
             */
            const lines = shown.split('\n',);
            expect(lines[1],).toBe(lineOf({
              id: 300,
              status: 'completed',
              conclusion: 'success',
            },),);
            expect(lines[2],).toBe(lineOf({
              id: 200,
              status: 'completed',
              conclusion: 'success',
            },),);
            expect(lines[3],).toBe(lineOf({
              id: 100,
              status: 'completed',
              conclusion: 'success',
            },),);
            /**
             What the stand-in `gh` was asked.
             */
            const log = await readFile(
              fixture.ghLog,
              { encoding: 'utf8', },
            );
            expect(log,).toContain('api repos/Aquaticats/Monochromatic/actions/runs/100\n',);
          },
        },),
        it({
          name: 'logs an ask that fails and goes on with the next ask',
          fn: async () => {
            await using fixture = await makeFixture();
            await setPlan({
              fixture,
              served: {
                list: [
                  {
                    status: 1,
                    stderr: 'gh: API rate limit exceeded (HTTP 403)',
                  },
                  { json: { workflow_runs: [runOf({ id: 100, }),], }, },
                ],
              },
            },);
            /**
             The writer process.
             */
            await using writer = startWriter({
              fixture,
              words: [
                `--file=${fixture.list}`,
                '--seconds-between-asks=0.02',
              ],
            },);
            await waitUntil({
              what: 'the next ask to write the list',
              command: writer.ended,
              condition: async () => {
                /**
                 The file's text, when it is there.
                 */
                const shown = await fileTextOrNothing(fixture.list,);
                return (shown !== NO_FILE_TEXT) && shown.includes(lineOf({ id: 100, }),);
              },
            },);
            /**
             What the writer logged.
             */
            const logged = writer.stderr.join('',);
            expect(logged,).toContain('asking GitHub for runs failed',);
            expect(logged,).toContain('rate limit',);
            /**
             What the stand-in `gh` was asked.
             */
            const log = await readFile(
              fixture.ghLog,
              { encoding: 'utf8', },
            );
            expect(log.split('\n',).filter(function notEmpty(line,) {
              return line !== '';
            },).length,).toBeGreaterThanOrEqual(2,);
          },
        },),
        it({
          name: 'asks again for a held run after an ask for it failed',
          fn: async () => {
            await using fixture = await makeFixture();
            await writeList({
              file: fixture.list,
              askedAt: new Date()
                .toISOString(),
              lines: [lineOf({ id: 100, }),],
            },);
            await setPlan({
              fixture,
              served: {
                list: [{ json: { workflow_runs: [runOf({
                  id: 200,
                  status: 'completed',
                  conclusion: 'success',
                },),], }, }],
                runs: {
                  100: [
                    {
                      status: 1,
                      stderr: 'gh: Bad Gateway (HTTP 502)',
                    },
                    { json: runOf({
                      id: 100,
                      status: 'completed',
                      conclusion: 'success',
                    },), },
                  ],
                },
              },
            },);
            /**
             The writer process.
             */
            await using writer = startWriter({
              fixture,
              words: [
                `--file=${fixture.list}`,
                '--seconds-between-asks=0.02',
              ],
            },);
            await waitUntil({
              what: 'the ask after the failed one to say that run 100 succeeded',
              command: writer.ended,
              condition: async () => {
                /**
                 The file's text, when it is there.
                 */
                const shown = await fileTextOrNothing(fixture.list,);
                return (shown !== NO_FILE_TEXT) && shown.includes(lineOf({
                  id: 100,
                  status: 'completed',
                  conclusion: 'success',
                },),);
              },
            },);
            expect(writer.stderr.join('',),).toContain('run 100 could not be read',);
          },
        },),
        it({
          name: 'marks a held run that GitHub no longer has completed unknown',
          fn: async () => {
            await using fixture = await makeFixture();
            await writeList({
              file: fixture.list,
              askedAt: new Date()
                .toISOString(),
              lines: [lineOf({ id: 100, }),],
            },);
            await setPlan({
              fixture,
              served: {
                list: [{ json: { workflow_runs: [runOf({
                  id: 200,
                  status: 'completed',
                  conclusion: 'success',
                },),], }, }],
                runs: {
                  100: [{
                    status: 1,
                    stderr: 'gh: Not Found (HTTP 404)',
                  },],
                },
              },
            },);
            /**
             The writer process.
             */
            await using writer = startWriter({
              fixture,
              words: [
                `--file=${fixture.list}`,
                '--seconds-between-asks=0.02',
              ],
            },);
            await waitUntil({
              what: 'the held line of run 100 to say completed unknown',
              command: writer.ended,
              condition: async () => {
                /**
                 The file's text, when it is there.
                 */
                const shown = await fileTextOrNothing(fixture.list,);
                return (shown !== NO_FILE_TEXT) && shown.includes(lineOf({
                  id: 100,
                  status: 'completed',
                  conclusion: 'unknown',
                },),);
              },
            },);
            expect(writer.stderr.join('',),).toContain('run 100 could not be read',);
          },
        },),
        it({
          name: 'keeps the list under XDG_STATE_HOME when the caller names no file',
          fn: async () => {
            await using fixture = await makeFixture();
            await setPlan({
              fixture,
              served: {
                list: [{ json: { workflow_runs: [runOf({ id: 100, }),], }, }],
              },
            },);
            /**
             The default file under the fixture's state folder.
             */
            const stateFile = join(
              fixture.state,
              'pi-github-runs',
              'runs.txt',
            );
            /**
             The writer process.
             */
            await using writer = startWriter({
              fixture,
              words: ['--seconds-between-asks=0.02',],
            },);
            await waitUntil({
              what: 'the list under XDG_STATE_HOME',
              command: writer.ended,
              condition: async () => {
                /**
                 The file's text, when it is there.
                 */
                const shown = await fileTextOrNothing(stateFile,);
                return (shown !== NO_FILE_TEXT) && shown.includes(lineOf({ id: 100, }),);
              },
            },);
            expect(await shownListTextOf(stateFile,),).toContain(lineOf({ id: 100, }),);
          },
        },),
      ],
    },),
    describe({
      name: 'wait-for-a-github-run',
      children: [
        it({
          name: 'waits through a new run and ends 0 with its line when the run succeeds',
          fn: async () => {
            await using fixture = await makeFixture();
            await setPlan({
              fixture,
              served: {
                list: [
                  { json: { workflow_runs: [], }, },
                  { json: { workflow_runs: [runOf({ id: 100, }),], }, },
                  { json: { workflow_runs: [runOf({
                    id: 100,
                    status: 'completed',
                    conclusion: 'success',
                  },),], }, },
                ],
                runs: {
                  100: [{ json: {
                    run_attempt: 1,
                    status: 'completed',
                  }, },],
                },
              },
            },);
            /**
             The writer process.
             */
            await using writer = startWriter({
              fixture,
              words: [
                `--file=${fixture.list}`,
                '--seconds-between-asks=0.05',
              ],
            },);
            await waitUntil({
              what: 'the writer to make the list before the run appears',
              command: writer.ended,
              condition: async () => {
                /**
                 The file's text, when it is there.
                 */
                const shown = await fileTextOrNothing(fixture.list,);
                return (shown !== NO_FILE_TEXT) && shown.startsWith('# asked ',);
              },
            },);
            /**
             What the waiter answered.
             */
            const ran = await runWaiter({
              fixture,
              words: [
                '--run=100',
                `--file=${fixture.list}`,
                `--deadline-seconds=${String(COMMAND_DEADLINE_SECONDS,)}`,
                '--period-seconds=0.02',
                `--seconds-between-asks=${String(COMMAND_DEADLINE_SECONDS,)}`,
              ],
            },);
            expect(ran.status,).toBe(0,);
            expect(ran.stdout,).toBe(`${lineOf({
              id: 100,
              status: 'completed',
              conclusion: 'success',
            },)}\n`,);
            expect(await runCheckCallCountOf({ fixture, runId: 100, },),).toBe(1,);
          },
        },),
        it({
          name: 'ends 1 with the run line when the run completed with another conclusion',
          fn: async () => {
            await using fixture = await makeFixture();
            await writeList({
              file: fixture.list,
              askedAt: new Date()
                .toISOString(),
              lines: [lineOf({
                id: 100,
                status: 'completed',
                conclusion: 'failure',
              },),],
            },);
            await setPlan({
              fixture,
              served: {
                list: [],
                runs: {
                  100: [{ json: {
                    run_attempt: 1,
                    status: 'completed',
                  }, },],
                },
              },
            },);
            /**
             What the waiter answered.
             */
            const ran = await runWaiter({
              fixture,
              words: [
                '--run=100',
                `--file=${fixture.list}`,
                `--deadline-seconds=${String(COMMAND_DEADLINE_SECONDS,)}`,
                '--period-seconds=0.02',
                `--seconds-between-asks=${String(COMMAND_DEADLINE_SECONDS,)}`,
              ],
            },);
            expect(ran.status,).toBe(1,);
            expect(ran.stdout,).toBe(`${lineOf({
              id: 100,
              status: 'completed',
              conclusion: 'failure',
            },)}\n`,);
            expect(await runCheckCallCountOf({ fixture, runId: 100, },),).toBe(1,);
          },
        },),
        it({
          name: 'waits for a run the list calls completed after GitHub says it started again, and names the attempt',
          fn: async () => {
            await using fixture = await makeFixture();
            /**
             The first attempt's line as the list still holds it.
             */
            const firstAttempt = lineOf({ id: 100, status: 'completed', conclusion: 'failure', attempt: 1, },);
            /**
             The second attempt's line the list gets once the writer catches up.
             */
            const secondAttempt = lineOf({ id: 100, status: 'completed', conclusion: 'success', attempt: 2, },);
            await writeList({
              file: fixture.list,
              askedAt: new Date()
                .toISOString(),
              lines: [firstAttempt,],
            },);
            await setPlan({
              fixture,
              served: {
                list: [],
                runs: {
                  100: [{ json: {
                    run_attempt: 2,
                    status: 'in_progress',
                  }, },],
                },
              },
            },);
            /**
             The waiter still running after its one check of GitHub.
             */
            const waiting = runWaiter({
              fixture,
              words: [
                '--run=100',
                `--file=${fixture.list}`,
                `--deadline-seconds=${HANG_BOUND_MILLISECONDS / 1_000}`,
                '--period-seconds=0.02',
                `--seconds-between-asks=${HANG_BOUND_MILLISECONDS / 1_000}`,
              ],
            },);
            await waitUntil({
              what: 'the wait to ask GitHub about run 100',
              command: waiting,
              condition: async () => (await runCheckCallCountOf({ fixture, runId: 100, },)) === 1,
            },);
            await writeList({
              file: fixture.list,
              askedAt: new Date()
                .toISOString(),
              lines: [secondAttempt,],
            },);
            const ran = await waiting;
            expect(ran.status,).toBe(0,);
            expect(ran.stdout,).toBe(`${secondAttempt}\n`,);
            expect(ran.stdout,).toContain('| 2',);
            expect(ran.stderr,).toBe('',);
            expect(await runCheckCallCountOf({ fixture, runId: 100, },),).toBe(1,);
          },
          timeout: HANG_BOUND_MILLISECONDS * 2,
        },),
        it({
          name: 'asks GitHub once while the stale completed line stands and the restarted run goes on',
          fn: async () => {
            await using fixture = await makeFixture();
            await writeList({
              file: fixture.list,
              askedAt: new Date()
                .toISOString(),
              lines: [lineOf({ id: 100, status: 'completed', conclusion: 'failure', attempt: 1, },),],
            },);
            await setPlan({
              fixture,
              served: {
                list: [],
                runs: {
                  100: [{ json: {
                    run_attempt: 2,
                    status: 'in_progress',
                  }, },],
                },
              },
            },);
            const ran = await runWaiter({
              fixture,
              words: [
                '--run=100',
                `--file=${fixture.list}`,
                '--deadline-seconds=0.15',
                '--period-seconds=0.03',
                `--seconds-between-asks=${String(COMMAND_DEADLINE_SECONDS,)}`,
              ],
            },);
            expect(ran.status,).toBe(3,);
            expect(ran.stdout,).toBe('',);
            expect(await runCheckCallCountOf({ fixture, runId: 100, },),).toBe(1,);
          },
        },),
        it({
          name: 'says GitHub did not answer the completed-run check and goes on by the list',
          fn: async () => {
            await using fixture = await makeFixture();
            /**
             The completed failure line the list holds.
             */
            const line = lineOf({ id: 100, status: 'completed', conclusion: 'failure', attempt: 1, },);
            await writeList({
              file: fixture.list,
              askedAt: new Date()
                .toISOString(),
              lines: [line,],
            },);
            await setPlan({
              fixture,
              served: {
                list: [],
                runs: {
                  100: [{
                    status: 1,
                    stderr: 'gh: Bad Gateway (HTTP 502)\n',
                  },],
                },
              },
            },);
            const ran = await runWaiter({
              fixture,
              words: [
                '--run=100',
                `--file=${fixture.list}`,
                `--deadline-seconds=${String(COMMAND_DEADLINE_SECONDS,)}`,
                '--period-seconds=0.02',
                `--seconds-between-asks=${String(COMMAND_DEADLINE_SECONDS,)}`,
              ],
            },);
            expect(ran.status,).toBe(1,);
            expect(ran.stdout,).toBe(`${line}\n`,);
            expect(ran.stderr,).toContain('GitHub did not answer');
            expect(ran.stderr,).toContain('Bad Gateway');
            expect(ran.stderr,).toContain('going on by the list');
            expect(await runCheckCallCountOf({ fixture, runId: 100, },),).toBe(1,);
          },
        },),
        it({
          name: 'ends 2 naming since when nobody wrote the list and how to start the writer when the list stands still',
          fn: async () => {
            await using fixture = await makeFixture();
            await writeList({
              file: fixture.list,
              askedAt: '2026-12-26T21:01:00.000Z',
              lines: [lineOf({ id: 100, }),],
            },);
            /**
             What the waiter answered.
             */
            const ran = await runWaiter({
              fixture,
              words: [
                '--run=100',
                `--file=${fixture.list}`,
                '--deadline-seconds=30',
                '--period-seconds=0.02',
                '--seconds-between-asks=0.05',
              ],
            },);
            expect(ran.status,).toBe(2,);
            expect(ran.stdout,).toBe('',);
            expect(ran.stderr,).toContain('2026-12-26T21:01:00.000Z',);
            expect(ran.stderr,).toContain('keep-the-list-of-github-runs',);
            expect(ran.stderr,).toContain('systemd-run',);
          },
        },),
        it({
          name: 'ends 3 when the deadline passes before the run is over',
          fn: async () => {
            await using fixture = await makeFixture();
            await writeList({
              file: fixture.list,
              askedAt: new Date()
                .toISOString(),
              lines: [lineOf({ id: 100, }),],
            },);
            /**
             What the waiter answered.
             */
            const ran = await runWaiter({
              fixture,
              words: [
                '--run=100',
                `--file=${fixture.list}`,
                '--deadline-seconds=0.15',
                '--period-seconds=0.03',
                `--seconds-between-asks=${String(COMMAND_DEADLINE_SECONDS,)}`,
              ],
            },);
            expect(ran.status,).toBe(3,);
            expect(ran.stderr,).toContain('the deadline passed',);
            expect(ran.stderr,).toContain('run 100',);
          },
        },),
        it({
          name: 'waits for a list that is not there until the deadline',
          fn: async () => {
            await using fixture = await makeFixture();
            /**
             What the waiter answered.
             */
            const ran = await runWaiter({
              fixture,
              words: [
                '--run=100',
                `--file=${fixture.list}`,
                `--deadline-seconds=${String(ABSENT_LIST_DEADLINE_SECONDS,)}`,
                '--period-seconds=0.03',
              ],
            },);
            expect(ran.status,).toBe(3,);
            expect(ran.stderr,).toContain('the deadline passed',);
            expect(ran.stderr,).toContain('holds no line',);
            expect(ran.stderr,).toContain('is absent; started it with systemd-run',);
            expect((await systemdRunCallsOf(fixture,)).length,).toBe(1,);
          },
        },),
        it({
          name: 'starts the writer when the list is stale and finds a run the writer renews',
          fn: async () => {
            await using fixture = await makeFixture();
            await writeList({
              file: fixture.list,
              askedAt: '2026-12-26T21:01:00.000Z',
              lines: [lineOf({ id: 100, }),],
            },);
            await setPlan({
              fixture,
              served: {
                list: [],
                runs: {
                  100: [{ json: {
                    run_attempt: 1,
                    status: 'completed',
                  }, },],
                },
              },
            },);
            await setSystemdRunPlan({
              fixture,
              plan: {
                updateList: {
                  file: fixture.list,
                  text: [
                    `# asked ${new Date()
                      .toISOString()}${HEADER_SUFFIX}`,
                    lineOf({
                      id: 100,
                      status: 'completed',
                      conclusion: 'success',
                    },),
                    '',
                  ].join('\n',),
                },
              },
            },);
            /**
             What the waiter answered.
             */
            const ran = await runWaiter({
              fixture,
              words: [
                '--run=100',
                `--file=${fixture.list}`,
                `--deadline-seconds=${String(COMMAND_DEADLINE_SECONDS,)}`,
                '--period-seconds=0.02',
                '--seconds-between-asks=0.05',
              ],
            },);
            expect(ran.status,).toBe(0,);
            expect(ran.stdout,).toBe(`${lineOf({
              id: 100,
              status: 'completed',
              conclusion: 'success',
            },)}\n`,);
            expect(ran.stderr,).toContain('started it with systemd-run',);
            /**
             The one systemd-run call's words.
             */
            const calls = await systemdRunCallsOf(fixture,);
            expect(calls.length,).toBe(1,);
            const words = calls[0] ?? [];
            expect(words,).toContain('--user',);
            expect(words,).toContain('--unit=keep-the-list-of-github-runs',);
            expect(words,).toContain(`--setenv=HOME=${fixture.home}`,);
            expect(words.find(function isPath(word,) {
              return word.startsWith('--setenv=PATH=',);
            },),).toContain('.cache/chromapm-bin:/usr/bin',);
            expect(words.some(function isWriterEntry(word,) {
              return word.endsWith('keep-the-list-of-github-runs.ts',) || word.endsWith('keep-the-list-of-github-runs.mjs',);
            },),).toBe(true,);
            expect(words,).toContain(`--file=${fixture.list}`,);
          },
        },),
        it({
          name: 'starts one writer when two waits find the list stale together and finds the writer unit standing after a refusal',
          fn: async () => {
            await using fixture = await makeFixture();
            await writeList({
              file: fixture.list,
              askedAt: '2026-12-26T21:01:00.000Z',
              lines: [lineOf({ id: 100, }),],
            },);
            /**
             The lock the first stand-in systemd-run makes and the second finds.
             */
            const lock = join(
              fixture.path,
              'writer.lock',
            );
            /**
             The file the one winning start marks.
             */
            const startMarker = join(
              fixture.path,
              'writer-starts.txt',
            );
            await setPlan({
              fixture,
              served: {
                list: [],
                runs: {
                  100: [{ json: {
                    run_attempt: 1,
                    status: 'completed',
                  }, },],
                },
              },
            },);
            await setSystemdRunPlan({
              fixture,
              plan: {
                lock,
                startMarker,
                delayMilliseconds: 1_200,
                systemctl: { stdout: 'active\n', status: 0 },
                updateList: {
                  file: fixture.list,
                  text: [
                    `# asked ${new Date()
                      .toISOString()}${HEADER_SUFFIX}`,
                    lineOf({
                      id: 100,
                      status: 'completed',
                      conclusion: 'success',
                    },),
                    '',
                  ].join('\n',),
                },
              },
            },);
            /**
             The words both waits are given.
             */
            const words = [
              '--run=100',
              `--file=${fixture.list}`,
              `--deadline-seconds=${String(COMMAND_DEADLINE_SECONDS,)}`,
              '--period-seconds=0.02',
              '--seconds-between-asks=0.05',
            ];
            const both = await Promise.all([
              runWaiter({ fixture, words, }),
              runWaiter({ fixture, words, }),
            ],);
            expect(both.map(function statusOf(ran,) {
              return ran.status;
            },),).toStrictEqual([0, 0,],);
            for (const ran of both) {
              expect(ran.stderr,).toContain('started it with systemd-run',);
            }
            /**
             How many starts the winner marked.
             */
            const starts = (await readFile(
              startMarker,
              { encoding: 'utf8', },
            )).split('\n',)
              .filter(function notEmpty(line,) {
                return line !== '';
              },);
            expect(starts.length,).toBe(1,);
            expect((await systemdRunCallsOf(fixture,)).length,).toBe(2,);
          },
        },),
        it({
          name: 'takes an activating writer unit after a refused start as the wait\'s writer',
          fn: async () => {
            await using fixture = await makeFixture();
            await writeList({
              file: fixture.list,
              askedAt: '2026-12-26T21:01:00.000Z',
              lines: [lineOf({ id: 100, }),],
            },);
            await setPlan({
              fixture,
              served: {
                list: [],
                runs: {
                  100: [{ json: {
                    run_attempt: 1,
                    status: 'completed',
                  }, },],
                },
              },
            },);
            await setSystemdRunPlan({
              fixture,
              plan: {
                refusal: 'Failed to start transient service unit: Unit keep-the-list-of-github-runs.service was already loaded or has a fragment file.\n',
                status: 1,
                systemctl: { stdout: 'activating\n', status: 3 },
                updateListOnRefusal: true,
                updateList: {
                  file: fixture.list,
                  text: [
                    `# asked ${new Date()
                      .toISOString()}${HEADER_SUFFIX}`,
                    lineOf({
                      id: 100,
                      status: 'completed',
                      conclusion: 'success',
                    },),
                    '',
                  ].join('\n',),
                },
              },
            },);
            const ran = await runWaiter({
              fixture,
              words: [
                '--run=100',
                `--file=${fixture.list}`,
                `--deadline-seconds=${String(COMMAND_DEADLINE_SECONDS,)}`,
                '--period-seconds=0.02',
                '--seconds-between-asks=0.05',
              ],
            },);
            expect(ran.status,).toBe(0,);
            expect(ran.stderr,).toContain('started it with systemd-run',);
          },
        },),
        it({
          name: 'shows a refused systemd-run with its words and ends refused when the writer unit is not active',
          fn: async () => {
            await using fixture = await makeFixture();
            await writeList({
              file: fixture.list,
              askedAt: '2026-12-26T21:01:00.000Z',
              lines: [lineOf({ id: 100, }),],
            },);
            await setSystemdRunPlan({
              fixture,
              plan: {
                refusal: 'the stand-in systemd-run refused: the manager is away\n',
                status: 1,
                systemctl: { stdout: 'inactive\n', status: 3 },
              },
            },);
            /**
             What the waiter answered.
             */
            const ran = await runWaiter({
              fixture,
              words: [
                '--run=100',
                `--file=${fixture.list}`,
                `--deadline-seconds=${String(COMMAND_DEADLINE_SECONDS,)}`,
                '--period-seconds=0.02',
                '--seconds-between-asks=0.05',
              ],
            },);
            expect(ran.status,).toBe(2,);
            expect(ran.stderr,).toContain('the stand-in systemd-run refused: the manager is away',);
            expect(ran.stderr,).toContain('systemd-run --user --unit=keep-the-list-of-github-runs',);
            expect((await systemdRunCallsOf(fixture,)).length,).toBe(1,);
          },
        },),
        it({
          name: 'ends stale as today when a guarded run\'s stand-in refuses systemd-run',
          fn: async () => {
            await using fixture = await makeFixture();
            await writeList({
              file: fixture.list,
              askedAt: '2026-12-26T21:01:00.000Z',
              lines: [lineOf({ id: 100, }),],
            },);
            await setSystemdRunPlan({
              fixture,
              plan: {
                refusal: '`systemd-run --user` is refused, and nothing was sent: a guard refusal\n',
                status: 77,
                systemctl: { stderr: 'a guarded systemctl refusal\n', status: 77 },
              },
            },);
            /**
             What the waiter answered.
             */
            const ran = await runWaiter({
              fixture,
              words: [
                '--run=100',
                `--file=${fixture.list}`,
                `--deadline-seconds=${String(COMMAND_DEADLINE_SECONDS,)}`,
                '--period-seconds=0.02',
                '--seconds-between-asks=0.05',
              ],
            },);
            expect(ran.status,).toBe(2,);
            expect(ran.stderr,).toContain('a guard refusal',);
            expect(ran.stderr,).toContain('systemd-run --user --unit=keep-the-list-of-github-runs',);
            expect((await systemdRunCallsOf(fixture,)).length,).toBe(1,);
          },
        },),
        it({
          name: 'counts the list stale again only after the new writer\'s grace has passed',
          fn: async () => {
            await using fixture = await makeFixture();
            await writeList({
              file: fixture.list,
              askedAt: '2026-12-26T21:01:00.000Z',
              lines: [lineOf({ id: 100, }),],
            },);
            /**
             What the waiter answered.
             */
            const ran = await runWaiter({
              fixture,
              words: [
                '--run=100',
                `--file=${fixture.list}`,
                `--deadline-seconds=${String(COMMAND_DEADLINE_SECONDS,)}`,
                '--period-seconds=0.02',
                '--seconds-between-asks=0.05',
              ],
            },);
            expect(ran.status,).toBe(2,);
            expect(ran.stderr,).toContain('started it with systemd-run',);
            expect(ran.stderr,).toContain('2026-12-26T21:01:00.000Z',);
            expect(ran.stderr,).toContain('start it with systemd-run --user --unit=keep-the-list-of-github-runs',);
            expect((await systemdRunCallsOf(fixture,)).length,).toBe(1,);
          },
        },),
        it({
          name: 'goes on by a stale list while its writer runs, and takes the run from the list that comes later',
          fn: async () => {
            await using fixture = await makeFixture();
            await writeList({
              file: fixture.list,
              askedAt: '2026-12-31T20:11:28.821Z',
              lines: [lineOf({ id: 100, }),],
            },);
            await setPlan({
              fixture,
              served: {
                list: [],
                runs: {
                  100: [{ json: {
                    run_attempt: 1,
                    status: 'completed',
                  }, },],
                },
              },
            },);
            await setSystemdRunPlan({
              fixture,
              plan: {
                systemctl: { stdout: 'active\n', status: 0 },
                listOnceTheWriterIsAskedAbout: {
                  file: fixture.list,
                  text: [
                    `# asked ${new Date()
                      .toISOString()}${HEADER_SUFFIX}`,
                    lineOf({
                      id: 100,
                      status: 'completed',
                      conclusion: 'success',
                    },),
                    '',
                  ].join('\n',),
                },
              },
            },);
            /**
             What the waiter answered.
             */
            const ran = await runWaiter({
              fixture,
              words: [
                '--run=100',
                `--file=${fixture.list}`,
                `--deadline-seconds=${String(COMMAND_DEADLINE_SECONDS,)}`,
                '--period-seconds=0.02',
                '--seconds-between-asks=0.05',
              ],
            },);
            expect(ran.status,).toBe(0,);
            expect(ran.stderr.split('its writer still runs',).length,).toBe(2,);
            expect(ran.stderr,).toContain('journalctl --user --unit=keep-the-list-of-github-runs',);
            expect((await systemdRunCallsOf(fixture,)).length,).toBe(1,);
          },
        },),
        it({
          name: 'starts nothing when the list is fresh',
          fn: async () => {
            await using fixture = await makeFixture();
            await writeList({
              file: fixture.list,
              askedAt: new Date()
                .toISOString(),
              lines: [lineOf({ id: 100, }),],
            },);
            /**
             What the waiter answered.
             */
            const ran = await runWaiter({
              fixture,
              words: [
                '--run=100',
                `--file=${fixture.list}`,
                '--deadline-seconds=0.15',
                '--period-seconds=0.03',
                `--seconds-between-asks=${String(COMMAND_DEADLINE_SECONDS,)}`,
              ],
            },);
            expect(ran.status,).toBe(3,);
            expect(ran.stderr,).not.toContain('started it with',);
            expect((await systemdRunCallsOf(fixture,)).length,).toBe(0,);
          },
        },),
      ],
    },),
  ],
},);
