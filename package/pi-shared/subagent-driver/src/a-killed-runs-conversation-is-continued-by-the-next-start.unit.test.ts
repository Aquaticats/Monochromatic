/**
 A run whose unit was killed before it ended is continued in its conversation by the next start that names it with `sessionOf`.

 This is the state measured on 2026-12-08: at 13:39 the machine's out-of-memory daemon killed two rounds' units whole, neither run
 wrote a summary, and at 13:43 and 13:44 the session started each again with `sessionOf` naming the killed run and both starts failed
 with `SessionFileUnreadableError` whose cause was `ENOENT ... summary.json`, so a conversation of more than two hours was lost. Here
 the first start is the driver as its unit's main process, which is the process the daemon killed; this test starts it and signals the
 process number its own `execFile` gave back, the only number a run may signal. The second start is the whole chain of this package:
 `start-pi-run-when-a-pool-has-room` asks for a slot, the launcher makes the run folder and the unit command, and the stand-in
 `systemd-run` runs that command in this process's tree rather than asking this machine's service manager for a unit.

 Pi is this package's own fake Pi host, `stand-in-pi-for-tests.ts`: it speaks enough of the RPC protocol to take a prompt, answers the
 state ask with the session file it keeps, and logs what it was handed. No provider is reached and no unit of this machine is started.

 @module
 */

import {
  type ChildProcess,
  execFile,
} from 'node:child_process';
import {
  mkdir,
  mkdtemp,
  readdir,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import {
  delimiter,
  dirname,
  join,
} from 'node:path';
import {
  setTimeout as wait,
} from 'node:timers/promises';
import { promisify, } from 'node:util';
import { NO_BUS, } from '@monochromatic-dev/desktop-notification-core/ts/recording-service-fixture.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  BYTES_IN_A_GIBIBYTE,
  FREE_SPACE_FLOOR_BYTES,
  OPENCODE_GO,
  SCRATCH_ROOT_VARIABLE,
  errorCodeOf,
  makeAThrowawayRepository,
  sessionPathOfAStart,
  writeLauncher,
  writeProgram,
  writeSystemdRun,
} from '../dist/final/node/index.mjs';
import {
  aUserMessage,
  anAssistantSaying,
} from './a-session-file-of-a-run-fixture.ts';

//region Constants

/**
 How long one start of this test may take before the test gives up on it: the run's own wall clock, and everything the launcher does
 either side of it.
 */
const A_START_MILLISECONDS = 300_000;

/**
 Seconds the first run may last, which is far above the moment the test kills it: its subject is the kill, never the wall clock.
 */
const FIRST_RUN_WALL_SECONDS = 300;

/**
 Seconds the first run waits for a steering message once Pi settles, which keeps it alive past the prompt for the kill to land.
 */
const FIRST_RUN_IDLE_SECONDS = 120;

/**
 Milliseconds between two looks at the first run's feed.
 */
const LOOK_MILLISECONDS = 20;

/**
 The number of turns a start may take, which every start of this test is given rather than sized from a finished run of its name.
 */
const TURN_CAP = 10;

/**
 The name of the round this test's two runs belong to, which names their folders and the unit.
 */
const ROUND = 'a-killed-round';

/**
 The record a run writes of the session file Pi named (`the-record-of-a-runs-session-file.ts` holds the name and the shape).
 */
const SESSION_FILE_RECORD_NAME = 'session.json';

/**
 The copy a run makes of the session it resumes, before Pi reads anything of it.
 */
const RESUMED_SESSION_FILE_NAME = 'resumed-session.jsonl';

/**
 The caps every start of this test is given, which are the words a launcher accepts and which reach no manager here.
 */
const UNIT_CAPS = {
  cpu: 800,
  memory: '1G',
  tasks: 100,
} as const;

/**
 The provider and model every start of this test names, which is the pair this package's own check-after-a-merge start names: no
 request leaves the stand-in Pi, so the names only have to be a pair the pool table holds and takes new runs for.
 */
const PROVIDER = OPENCODE_GO.provider;
const MODEL = OPENCODE_GO.model;

/**
 Room on the build volume the gate reads, which is above the floor a start needs.
 */
const FREE_SPACE_BYTES = String(FREE_SPACE_FLOOR_BYTES + BYTES_IN_A_GIBIBYTE,);

/**
 Specialized promisified `execFile`, typed through Node's own adapter contract.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;
const execFileAsync = promisifyExecFile(execFile,);

//endregion Constants

//region The folders and programs of this test

/**
 The folders and programs one test makes, and the disposer that removes them.
 */
type ATestFolder = {
  readonly path: string;
  readonly repository: string;
  readonly runs: string;
  readonly home: string;
  readonly bins: string;
  readonly processes: string;
  readonly log: string;
  readonly promptFile: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Makes the throwaway repository, the runs folder, the home and the stand-in programs this test's starts find.

 @returns the folders and the log the stand-in Pi writes

 @example
 ```ts
 await using folder = await makeFolder();
 ```
 */
async function makeFolder(): Promise<ATestFolder> {
  /**
   The folder.
   */
  const path = await mkdtemp(join(scratchRoot(), 'a-killed-runs-conversation-',),);
  /**
   The throwaway repository the runs work in, which is the checkout a start reads.
   */
  const repository = join(path, 'repository',);
  /**
   The runs folder, which holds the run folder of each run of this test and nothing of this machine's.
   */
  const runs = join(path, 'runs',);
  /**
   The home of this test, whose `temp/agent` holds a run's scratch folder.
   */
  const home = join(path, 'home',);
  /**
   The folder this test's stand-in programs are written in.
   */
  const bins = join(path, 'bin',);
  /**
   The process folder, holding no process at all: no start of this test reads this machine's process table.
   */
  const processes = join(path, 'proc',);
  await Promise.all([
    mkdir(runs, { recursive: true, },),
    mkdir(home, { recursive: true, },),
    mkdir(bins, { recursive: true, },),
    mkdir(processes, { recursive: true, },),
  ],);
  /**
   The one-line brief each start is handed.
   */
  const promptFile = join(path, 'prompt.md',);
  await writeFile(promptFile, 'The one-line brief of a run whose unit was killed.\n',);
  await makeAThrowawayRepository(repository,);
  return {
    path,
    repository,
    runs,
    home,
    bins,
    processes,
    log: join(path, 'commands.log',),
    promptFile,
    async [Symbol.asyncDispose]() {
      await rm(path, { recursive: true, force: true, },);
    },
  };
}

/**
 Writes the programs the launcher, the gate and the driver find on their `PATH`: `mise`, `systemctl`, `systemd-run`, `git` and `pi`.

 The `PATH` a session is given answers `launcher exec -- printenv PATH` with itself, so the programs a start resolves are the ones of this
 folder and the node that runs them. `systemd-run` runs the unit's own command in this process's tree rather than asking this
 machine's manager for a unit, and `systemctl` names no unit of this machine.

 @param folder - the folder whose programs are written

 @example
 ```ts
 await writeStandIns({ folder });
 ```
 */
async function writeStandIns({ folder }: { readonly folder: ATestFolder },): Promise<void> {
  /**
   The `PATH` a session's own processes get.
   */
  const sessionPath = sessionPathOfAStart({ programFolder: folder.bins, },);
  await writeLauncher({
    folder: folder.bins,
    sessionPath,
  },);
  await writeProgram({
    folder: folder.bins,
    name: 'systemctl',
    body: `case "$*" in
  *'--property=LoadState'*)
    printf '%s\\n' 'not-found'
    exit 0
    ;;
  *'is-active'*)
    printf '%s\\n' 'inactive'
    exit 0
    ;;
esac
printf '%s\\n' ''
exit 0
`,
  },);
  await writeSystemdRun(folder.bins,);
  // The git questions a start asks: the wrapper's own help, which the launcher reads as the policy namespace's line, the checkout a
  // command runs in, and the branch a run reads. The wrapper answers these for the throwaway repository, which this stand-in stands
  // in for so that no guard of this machine's checkout decides what the test does.
  await writeProgram({
    folder: folder.bins,
    name: 'git',
    body: `case "$*" in
  *'monochromatic-git-policy-cli --help'*)
    printf '%s\\n' 'Usage: git monochromatic-git-policy-cli <command> [options]'
    ;;
  *'rev-parse --show-toplevel'*)
    printf '%s\\n' "$FAKE_CHECKOUT"
    ;;
  *'rev-parse --path-format=absolute --absolute-git-dir'*)
    printf '%s\\n' "$FAKE_CHECKOUT/.git"
    ;;
  *'rev-parse --path-format=absolute --git-common-dir'*)
    printf '%s\\n' "$FAKE_CHECKOUT/.git"
    ;;
  *'rev-parse --verify'*)
    exit 0
    ;;
  *'worktree add'*)
    for word in "$@"; do
      case "$word" in
        "$FAKE_CHECKOUT"/*)
          mkdir --parents "$word"
          ;;
      esac
    done
    ;;
  *'status --porcelain'*)
    exit 0
    ;;
  *'symbolic-ref'*)
    printf '%s\\n' 'refs/heads/feat/a-killed-round'
    ;;
esac
exit 0
`,
  },);
  // Pi is this package's own fake host, and the variables it reads are set here because a unit inherits nothing of this test's
  // environment: the stand-in `systemd-run` hands the unit its `PATH` and its home alone.
  await writeProgram({
    folder: folder.bins,
    name: 'pi',
    body: `if [ "$1" = '--help' ]; then
  printf '%s\\n' 'Usage: pi [options]'
  exit 0
fi
exec env STAND_IN_PI_SCENARIO='normal' STAND_IN_PI_LOG='${folder.log}' '${process.execPath}' '${new URL('stand-in-pi-for-tests.ts', import.meta.url,).pathname}' "$@"
`,
  },);
}

//endregion The folders and programs of this test

//region Running one start

/**
 The environment every start of this test runs with: the stand-in programs in front, a home of its own, the gate's two seams, and the
 folder the run's own temporary files are made under.

 @param folder - the folders of this test

 @returns the environment

 @example
 ```ts
 const environment = environmentOf({ folder });
 ```
 */
function environmentOf({ folder }: { readonly folder: ATestFolder },): Record<string, string> {
  /**
   The `PATH` the start finds its programs on: the folder's own, the node that runs the driver, and the machine's programs.
   */
  const path = [
    folder.bins,
    dirname(process.execPath,),
    '/usr/bin',
  ].join(delimiter,);
  return {
    PATH: path,
    HOME: folder.home,
    // A driver posts a notification about a call it holds open too long: this one has no bus to post it on.
    DBUS_SESSION_BUS_ADDRESS: NO_BUS,
    FAKE_CHECKOUT: folder.repository,
    FAKE_PATH: path,
    // The folder a run's own temporary files are made under, so the link a run's temporary folder is handed stands beside the
    // test's files rather than among the links of the runs this machine keeps.
    [SCRATCH_ROOT_VARIABLE]: folder.path,
    PI_RUNS_PROCESS_FOLDER: folder.processes,
    PI_RUNS_FREE_SPACE_BYTES: FREE_SPACE_BYTES,
    STAND_IN_PI_SCENARIO: 'normal',
    STAND_IN_PI_LOG: folder.log,
  };
}

/**
 Runs one command of this test to its end.

 @param words - the program and its words

 @param environment - the environment it runs with

 @param workingFolder - the folder it runs in

 @returns its status and both streams
 */
async function runToItsEnd({
  words,
  environment,
  workingFolder,
}: {
  readonly words: readonly string[];
  readonly environment: Record<string, string>;
  readonly workingFolder: string;
},): Promise<{
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
}> {
  try {
    /**
     What the command printed.
     */
    const done = await execFileAsync(words[0] ?? '', words.slice(1,), {
      cwd: workingFolder,
      env: environment,
      encoding: 'utf8',
      timeout: A_START_MILLISECONDS,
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
 Waits, bounded, until the first run's feed holds a line of one kind.

 @param feedFile - the feed the run writes

 @param kind - the kind of line to wait for

 @returns whether the line came before the bound

 @example
 ```ts
 const took = await waitForFeedLine({ feedFile, kind: 'prompt_sent' });
 ```
 */
async function waitForFeedLine({
  feedFile,
  kind,
}: {
  readonly feedFile: string;
  readonly kind: string;
},): Promise<boolean> {
  for (let look = 0; look < (A_START_MILLISECONDS / LOOK_MILLISECONDS); look += 1) {
    /**
     The feed's text, or nothing while the run has not made it yet.
     */
    let shown = '';
    try {
      // oxlint-disable-next-line eslint/no-await-in-loop -- one look at the feed, then a pause, then the next: the run is another process and the test must not outrun it; see doc/lint/sequential-awaits.md
      shown = await readFile(feedFile, 'utf8',);
    }
    catch (error) {
      // A feed not written yet is the run still starting, and anything else is a read this test has to hear about.
      if (errorCodeOf(error,) !== 'ENOENT') {
        throw error;
      }
      shown = '';
    }
    if (shown
      .split('\n',)
      .some(function isTheLine(line,) {
        return line.includes(`"kind":"${kind}"`,);
      },)) {
      return true;
    }
    // oxlint-disable-next-line eslint/no-await-in-loop -- as above
    await wait(LOOK_MILLISECONDS,);
  }
  return false;
}

//endregion Running one start

/**
 A first run this test started: its process, the way this case ends it, and the way out of the case that ends it too.

 The first run of this test is the driver as its unit's main process, which is the process the out-of-memory daemon kills. The
 number signalled is the one this test's own `execFile` gave back, which is the only number a run may signal.

 @param folder - the folders of this test

 @param environment - the environment the run is started with

 @param sessionContent - the messages the run's Pi keeps as its session, which the second start continues

 @returns the running first run, and its disposer
 */
async function startTheFirstRun({
  folder,
  environment,
  sessionContent,
}: {
  readonly folder: ATestFolder;
  readonly environment: Record<string, string>;
  readonly sessionContent: string;
},): Promise<{
  readonly process: ChildProcess;
  readonly endByTheKill: () => Promise<void>;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
}> {
  /**
   The first run, whose promise settles when the process does.
   */
  const running = execFileAsync(process.execPath, [
    new URL('drive-pi-subagent.ts', import.meta.url,).pathname,
    `--run-folder=${join(
      folder.runs,
      `${ROUND}-1`,
    )}`,
    `--working-folder=${folder.repository}`,
    `--prompt-file=${folder.promptFile}`,
    `--provider=${PROVIDER}`,
    `--model=${MODEL}`,
    `--wall-seconds=${String(FIRST_RUN_WALL_SECONDS,)}`,
    `--idle-seconds=${String(FIRST_RUN_IDLE_SECONDS,)}`,
    `--turn-cap=${String(TURN_CAP,)}`,
  ], {
    cwd: folder.repository,
    env: {
      ...environment,
      STAND_IN_PI_SESSION_CONTENT: sessionContent,
    },
    encoding: 'utf8',
    timeout: A_START_MILLISECONDS,
  },);
  /**
   What this case has done with the run, so that ending it twice is one kill and one wait.
   */
  const state: { ended: boolean } = { ended: false, };
  /**
   Waits for the process to be gone, which a killed run reports as a failure of its promise.
   */
  async function waitForItToEnd(): Promise<void> {
    if (state.ended) {
      return;
    }
    state.ended = true;
    try {
      await running;
    }
    catch (error) {
      // The run this test killed leaves the failure of its promise, which names the signal it took and nothing this case wants.
      if (!Error.isError(error,)) {
        throw error;
      }
    }
  }
  /**
   Sends the kill, and waits for the process to be gone.
   */
  async function endByTheKill(): Promise<void> {
    running.child.kill('SIGKILL',);
    await waitForItToEnd();
  }
  return {
    process: running.child,
    endByTheKill,
    async [Symbol.asyncDispose]() {
      await endByTheKill();
    },
  };
}

await describe({
  name: '',
  children: [
    describe({
      name: 'a run whose unit was killed',
      children: [
        it({
          name: 'is continued in its conversation by the next start whose sessionOf names it, from the record it left and through the gate',
          fn: async () => {
            await using folder = await makeFolder();
            await writeStandIns({ folder, },);
            /**
             The environment every start of this test runs with.
             */
            const environment = environmentOf({ folder, },);
            /**
             The run folder of the first run, which is the driver's own folder as its unit's main process.
             */
            const killedRunFolder = join(
              folder.runs,
              `${ROUND}-1`,
            );
            /**
             What the first run's Pi keeps as its session, which is the conversation the second start continues: two messages of
             the killed run's own.
             */
            const firstRunsMessages = aUserMessage({ text: 'the first thing that run was told', },)
              + anAssistantSaying({ text: 'and what it answered first', },);
            /**
             The first start, running as the unit's main process with the stand-in Pi beside it.
             */
            await using first = await startTheFirstRun({
              folder,
              environment,
              sessionContent: firstRunsMessages,
            },);
            // Pi took the prompt, which is where work begins and where a kill leaves a conversation worth continuing.
            expect(await waitForFeedLine({
              feedFile: join(
                killedRunFolder,
                'feed.jsonl',
              ),
              kind: 'prompt_sent',
            },),).toBe(true,);
            // The run recorded the session file Pi named, as soon as Pi's own state named it.
            /**
             What the first run recorded of its session file.
             */
            const recordedText = await readFile(
              join(
                killedRunFolder,
                SESSION_FILE_RECORD_NAME,
              ),
              'utf8',
            );
            /**
             The record, as the run wrote it.
             */
            const recorded = JSON.parse(recordedText,) as { readonly sessionFile?: string };
            expect(typeof recorded.sessionFile,).toBe('string',);
            /**
             The session file the first run's Pi kept.
             */
            const sessionFile = recorded.sessionFile ?? '';
            expect(await readFile(sessionFile, 'utf8',),).toBe(firstRunsMessages,);
            // The kill: SIGKILL to the unit's main process, which is what the out-of-memory daemon sends a unit it takes whole.
            await first.endByTheKill();
            expect(first.process.signalCode,).toBe('SIGKILL',);
            // The run never ended, so it wrote no summary: that is the state two starts met on 2026-12-08 at 13:43 and 13:44.
            expect((await readdir(killedRunFolder,)).includes('summary.json',),).toBe(false,);
            /**
             The second start, which is the whole chain of this package: the gate asks for a slot, the launcher makes the run folder
             and the unit command, and the stand-in `systemd-run` runs that command here.
             */
            const secondStart = await runToItsEnd({
              words: [
                process.execPath,
                new URL('start-pi-run-when-a-pool-has-room.ts', import.meta.url,).pathname,
                `--name=${ROUND}`,
                `--branch=none`,
                `--prompt=${folder.promptFile}`,
                `--cpu-percent=${String(UNIT_CAPS.cpu,)}`,
                `--memory=${UNIT_CAPS.memory}`,
                `--tasks=${String(UNIT_CAPS.tasks,)}`,
                '--wall=120',
                `--turn-cap=${String(TURN_CAP,)}`,
                `--runs-folder=${folder.runs}`,
                `--checkout-folder=${folder.repository}`,
                `--provider=${PROVIDER}`,
                `--model=${MODEL}`,
                `--session-of=${ROUND}-1`,
              ],
              environment,
              workingFolder: folder.repository,
            },);
            // `--branch=none` is no worktree and no branch of this repository, so a start that is refused before its unit says why.
            expect(`${secondStart.stdout}${secondStart.stderr}`,).toContain('slot free:',);
            /**
             The run folder the second start made, which is the next number of the round's name.
             */
            const continuedRunFolder = join(
              folder.runs,
              `${ROUND}-2`,
            );
            /**
             The copy the second run made of the session it was given, which is the file Pi resumes.
             */
            const continuedSession = await readFile(
              join(
                continuedRunFolder,
                RESUMED_SESSION_FILE_NAME,
              ),
              'utf8',
            );
            // The second run's first request is built from this file, and it holds the first run's messages: the conversation was
            // continued, and not begun again.
            expect(continuedSession,).toContain('the first thing that run was told',);
            expect(continuedSession,).toContain('and what it answered first',);
            /**
             The second run's own feed, which says what it resumed and where that copy was.
             */
            const continuedFeed = (await readFile(
              join(
                continuedRunFolder,
                'feed.jsonl',
              ),
              'utf8',
            )).split('\n',)
              .filter(function isALine(line,) {
                return line !== '';
              },)
              .map(function asData(line,) {
                return JSON.parse(line,) as Record<string, unknown>;
              },);
            /**
             What the second run says it resumed.
             */
            const resumed = continuedFeed.find(function isTheResume(entry,) {
              return entry.kind === 'session_resumed';
            },);
            expect(resumed?.masked,).toBe('into-a-copy',);
            expect(String(resumed?.copy,),).toContain(RESUMED_SESSION_FILE_NAME,);
            // The first run's session ended on a whole entry, so the continuation left nothing of it behind.
            expect(resumed?.dropped,).toBeUndefined();
            /**
             What the second run says of its own session file, which is the copy it resumed.
             */
            const recordedByTheContinuation = JSON.parse(await readFile(
              join(
                continuedRunFolder,
                SESSION_FILE_RECORD_NAME,
              ),
              'utf8',
            ),) as { readonly sessionFile?: string };
            expect(recordedByTheContinuation.sessionFile,).toBe(join(
              continuedRunFolder,
              RESUMED_SESSION_FILE_NAME,
            ),);
            /**
             What the fake Pi host was handed, one `arguments` line per start: the second start's line names the copy as `--session`.
             */
            const piArguments = (await readFile(folder.log, 'utf8',)).split('\n',)
              .filter(function isAnArgumentsLine(line,) {
                return line.startsWith('arguments ',);
              },)
              .map(function asWords(line,) {
                return JSON.parse(line.slice('arguments '.length,),) as readonly string[];
              },);
            expect(piArguments.length,).toBe(2,);
            expect(piArguments[1],).toContain('--session',);
            expect(piArguments[1],).toContain(join(
              continuedRunFolder,
              RESUMED_SESSION_FILE_NAME,
            ),);
            // The second run ended on its own, so the whole chain to the driver's own summary ran.
            /**
             What the continued run ended with.
             */
            const continuedSummary = JSON.parse(await readFile(
              join(
                continuedRunFolder,
                'summary.json',
              ),
              'utf8',
            ),) as { readonly endReason?: string };
            expect(continuedSummary.endReason,).toBe('idle',);
            // The killed run's own folder is untouched but for what that run wrote: no summary was made for it, and its session
            // file is exactly what its Pi left.
            expect(await readFile(sessionFile, 'utf8',),).toBe(firstRunsMessages,);
            expect((await readdir(killedRunFolder,)).includes('summary.json',),).toBe(false,);
          },
          timeout: A_START_MILLISECONDS * 2,
        },),
      ],
    },),
  ],
},);
