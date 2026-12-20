/**
 One wrapper branch check end to end against the package's stand-in backend, and the pieces of it a check reads before
 any machine is made: the account-full test, the worktree and publication steps, the landing handoff and the printed
 lines.

 No machine is rented here: the rented steps use the package's stand-in `mvm` and `node`, and the git steps use a
 throwaway repository with its own bare origin under the scratch folder.

 Unapproved and non-final: the owner declares completion.
 @module
 */
import {
  access,
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  GUEST_BACKENDS,
} from './mvm-guest-backend.ts';
import {
  listPrefixOf,
  machineCleanupOf,
} from './native-rented-branch-cleanup.ts';
import {
  landingCommandWordsOf,
  landingLogPathOf,
  runLandingCalls,
} from './native-rented-branch-landing.ts';
import {
  accountIsFullOf,
  filterSlugOf,
  runRentedTaskInWorktree,
  scriptActionOf,
  stepLogNameOf,
  stepNameSlugOf,
} from './native-rented-branch-task.ts';
import {
  PUBLISH_INTERVAL_MS,
  waitForPublishedOf,
} from './native-rented-branch-branching.ts';
import {
  main,
} from './native-rented-branch.ts';
import { RentedMachineError, } from './native-rented-machine-error.ts';
import {
  createGateScratchDirectory,
} from './stand-in-gate-programs-for-tests.ts';
import {
  createMvmStandIn,
  standInCalls,
  type StandInAnswer,
} from './stand-in-mvm-for-tests.ts';
import {
  environmentAFixtureChildMayInherit,
  standingGitProgram,
} from './fixture-git-environment-for-tests.ts';
import {
  type GateCommandOutcome,
  runGateCommand,
} from './native-gate-run.ts';

/**
 The fake fetch commit the delegate script hands the existing rented machine code.
 */
const FIXTURE_COMMIT = '0'.repeat(40,);

/**
 A nextest summary line, copied from
 `doc/the-three-service-pruned-controls-stage-a-removal-the-landing-really-meets-2026-12-08.md:381`.
 */
const SUMMARY_LINE
  = '     Summary [  24.057s] 290 tests run: 290 passed, 12356 skipped';

/**
 The fixed token the delegate script gives each action log in the stand-in machine's folder.
 */
const FIXTURE_CALL_TOKEN = 'fixture';

/**
 The git environment a fixture repository's commands run with.

 @returns the environment, with the standing Git search path and no session place
 */
function gitEnvironmentOf(): NodeJS.ProcessEnv {
  return {
    ...environmentAFixtureChildMayInherit(),
    GIT_AUTHOR_EMAIL: 'fixture@example.invalid',
    GIT_AUTHOR_NAME: 'Fixture',
    GIT_COMMITTER_EMAIL: 'fixture@example.invalid',
    GIT_COMMITTER_NAME: 'Fixture',
    GIT_CONFIG_GLOBAL: '/dev/null',
    GIT_CONFIG_NOSYSTEM: '1',
    PATH: '/usr/bin:/bin',
  };
}

/**
 Run one git command in a fixture folder.

 @param cwd - the folder the command runs in

 @param args - the git words after the program

 @returns the command's answer

 @throws Error when the command exited nonzero
 */
async function gitIn({
  cwd,
  args,
}: {
  readonly cwd: string;
  readonly args: readonly string[];
},): Promise<GateCommandOutcome> {
  /**
   What git answered.
   */
  const answer = await runGateCommand({
    program: standingGitProgram,
    args,
    deadlineMilliseconds: 60_000,
    environment: gitEnvironmentOf(),
    workingDirectory: cwd,
  },);
  if (answer.status !== 0)
    throw new Error(`git ${args.join(' ',)} in ${cwd} exited ${String(answer.status,)}: ${answer.stderr}`);
  return answer;
}

/**
 Write one file and the folders above it.

 @param path - the file's path

 @param text - the file's whole text
 */
async function writeFileAt({ path, text, }: { readonly path: string; readonly text: string; },): Promise<void> {
  await mkdir(
    dirname(path,),
    { recursive: true, },
  );
  await writeFile(
    path,
    text,
  );
}

/**
 One throwaway repository with its bare origin and one branch that is not checked out in the main checkout.

 @param scratch - the fixture's own folder

 @param files - the files the base commit holds, keyed by path below the repository

 @param branch - the branch the check runs on

 @returns the main checkout, the bare origin and the branch
 */
async function createRepository({
  scratch,
  files = {},
  branch = 'fix/topic',
}: {
  readonly scratch: string;
  readonly files?: Readonly<Record<string, string>>;
  readonly branch?: string;
},): Promise<{
  readonly mainPath: string;
  readonly originPath: string;
  readonly branch: string;
}> {
  /**
   The main checkout's folder.
   */
  const mainPath = join(
    scratch,
    'main',
  );
  /**
   The bare origin's folder.
   */
  const originPath = join(
    scratch,
    'origin.git',
  );
  await gitIn({
    cwd: scratch,
    args: [
      'init',
      '--initial-branch=main',
      mainPath,
    ],
  },);
  await gitIn({
    cwd: scratch,
    args: [
      'init',
      '--bare',
      originPath,
    ],
  },);
  await Promise.all(Object.entries(files,).map(function writeOne([name, text,],): Promise<void> {
    return writeFileAt({
      path: join(
        mainPath,
        name,
      ),
      text,
    },);
  },),);
  await gitIn({
    cwd: mainPath,
    args: [
      'add',
      '--all',
    ],
  },);
  await gitIn({
    cwd: mainPath,
    args: [
      'commit',
      '--allow-empty',
      '-m',
      'base',
    ],
  },);
  await gitIn({
    cwd: mainPath,
    args: [
      'branch',
      branch,
    ],
  },);
  await gitIn({
    cwd: mainPath,
    args: [
      'remote',
      'add',
      'origin',
      originPath,
    ],
  },);
  return {
    mainPath,
    originPath,
    branch,
  };
}

/**
 Write one settings file and its landing settings file.

 @param folder - the folder both files stand in

 @param settings - the settings object

 @param land - the landing settings file's name

 @returns the settings file's path and the landing settings file's path
 */
async function writeBranchSettings({
  folder,
  settings,
  land = 'land-fixture.json',
}: {
  readonly folder: string;
  readonly settings: Readonly<Record<string, unknown>>;
  readonly land?: string;
},): Promise<{
  readonly settingsPath: string;
  readonly landSettingsPath: string;
}> {
  /**
   The settings file's path.
   */
  const settingsPath = join(
    folder,
    'beam.json',
  );
  /**
   The landing settings file's path.
   */
  const landSettingsPath = join(
    folder,
    land,
  );
  await writeFile(
    settingsPath,
    `${JSON.stringify(settings,)}\n`,
  );
  await writeFile(
    landSettingsPath,
    '{"find":"fix/topic"}\n',
  );
  return {
    settingsPath,
    landSettingsPath,
  };
}

/**
 The settings of one injected-runner case: one machine, one linter and one library filter unless a case changes them.

 @param overrides - the fields to replace

 @returns the settings object
 */
function settingsOf(overrides: Readonly<Record<string, unknown>> = {},): Record<string, unknown> {
  return {
    branch: 'fix/topic',
    letters: 'qa',
    'letters for the tests': 'qb',
    library: [],
    program: [],
    known: [],
    land: 'land-fixture.json',
    lints: [],
    'merge main': true,
    'one machine': true,
    ...overrides,
  };
}

/**
 The environment a fixture child uses: the stand-in programs first, the standing Git path and a home of the fixture.

 @param standIn - the stand-in fixture whose programs the child finds

 @param scratch - the fixture's own folder, which is the child's home

 @returns the environment record
 */
function fixtureEnvironmentOf({
  standIn,
  scratch,
}: {
  readonly standIn: { readonly environment: Readonly<Record<string, string>>; readonly programsDirectory: string };
  readonly scratch: string;
},): NodeJS.ProcessEnv {
  return {
    ...environmentAFixtureChildMayInherit(),
    ...standIn.environment,
    CHECK_HOME: undefined,
    DBUS_SESSION_BUS_ADDRESS: undefined,
    HOME: scratch,
    PATH: `${standIn.programsDirectory}:/usr/bin:/bin`,
    XDG_RUNTIME_DIR: undefined,
  };
}

/**
 A gate command result for a case's runner: status zero with the given streams unless the case says otherwise.

 @param status - the exit status

 @param stdout - standard output

 @param stderr - standard error

 @returns the answer record
 */
function answerOf({
  status = 0,
  stdout = '',
  stderr = '',
}: {
  readonly status?: number;
  readonly stdout?: string;
  readonly stderr?: string;
},): GateCommandOutcome {
  return {
    status,
    stdout,
    stderr,
    timedOut: false,
  };
}

/**
 One stand-in whose `mvm list` answers every listing with no machine.

 @returns the stand-in fixture
 */
async function emptyListStandIn() {
  return await createMvmStandIn({
    answers: {
      list: [
        {
          status: 0,
          stdout: '',
        },
      ],
    },
  },);
}

/**
 The landing command's words in the fixture: the stand-in script that marks its run.

 @param scratch - the fixture's own folder

 @returns the script path and the command words before the settings path
 */
async function landingStandInOf({ scratch, }: { readonly scratch: string; },): Promise<{
  readonly scriptPath: string;
  readonly command: readonly string[];
}> {
  /**
   The stand-in landing script's path.
   */
  const scriptPath = join(
    scratch,
    'landing-stand-in.mts',
  );
  await writeFile(
    scriptPath,
    `import { writeFile } from 'node:fs/promises';
const landSettings = process.argv[2]
await writeFile(landSettings + '.ran', 'ran')
console.log('bundles exit 0 ')
console.log('LANDED fix/topic')
`,
  );
  return {
    scriptPath,
    command: [
      process.execPath,
      scriptPath,
    ],
  };
}

/**
 The delegate branch script the default runner starts in the made worktree: it imports this package's existing
 `native-rented-machine.ts` and runs its main with the fixture's fixed log token, folder and commit source.
 */
function delegateSourceOf(): string {
  /**
   The existing rented-machine module's file URL.
   */
  const moduleUrl = `file://${join(
    import.meta.dirname,
    'native-rented-machine.ts',
  )}`;
  return `import { main } from ${JSON.stringify(moduleUrl)}
process.exitCode = await main({
  argv: process.argv.slice(2),
  root: process.cwd(),
  logDir: process.env.MVM_BRANCH_LOG_DIR,
  callToken: ${JSON.stringify(FIXTURE_CALL_TOKEN)},
  commitSource: { kind: 'fetch', commit: ${JSON.stringify(FIXTURE_COMMIT)}, remoteUrl: 'https://example.invalid/repo.git' },
})
`;
}

await describe({
  name: 'the resolved backend of a branch check\'s cleanup and task',
  children: [
    it({
      name: 'lists the round\'s prefix through the backend the check resolved, which for the virtual provider sweeps all three',
      fn: async () => {
        await using scratch = await createGateScratchDirectory({ prefix: 'branch-cleanup-backend-', },);
        await using standIn = await createMvmStandIn({
          answers: {
            list: [{ status: 0, stdout: 'qa-r1                    active libvirt\n', },],
          },
        },);
        /**
         What the prefix listing read.
         */
        const listed = await listPrefixOf({
          prefix: 'qa-',
          repositoryRoot: scratch.path,
          environment: {
            ...standIn.environment,
            MVM_BACKEND: 'ovh',
          },
          backend: GUEST_BACKENDS['local-beam-gcloud'],
        },);
        expect(listed.status,).toBe(0,);
        expect(listed.names,).toEqual(['qa-r1',],);
        expect(listed.output,).toContain('active libvirt',);
        expect(await standInCalls({ path: standIn.callsPath, },),).toEqual([
          JSON.stringify({ verb: 'list', args: ['--backend', 'local-beam-gcloud', 'list', '--prefix', 'qa-',], },),
        ],);
      },
    },),
    it({
      name: 'destroys both slots through the resolved backend and lists each prefix through it, naming the backend in the line',
      fn: async () => {
        await using scratch = await createGateScratchDirectory({ prefix: 'branch-cleanup-sweep-', },);
        await using standIn = await createMvmStandIn({
          answers: {
            list: [{ status: 0, stdout: '', },],
          },
        },);
        /**
         The printed lines.
         */
        const printed: string[] = [];
        /**
         Every rented task the cleanup asked for.
         */
        const requests: { readonly action: string; readonly slot: string; readonly backendKind: string }[] = [];
        /**
         The state that holds whether the listings proved the prefixes empty.
         */
        const state = { proved: true, };
        {
          await using _cleanup = machineCleanupOf({
            worktree: scratch.path,
            repositoryRoot: scratch.path,
            machines: { r1: 'qa-r1', r2: 'qb-r2', },
            letters: 'qa',
            testLetters: 'qb',
            environment: standIn.environment,
            backend: GUEST_BACKENDS['local-beam-gcloud'],
            runTask: async (request,) => {
              requests.push({ action: request.action, slot: request.slot, backendKind: request.backend.kind, },);
              return answerOf({},);
            },
            print: (line: string,) => {
              printed.push(line,);
            },
            state,
          },);
        }
        expect(state.proved,).toBe(true,);
        expect(requests,).toEqual([
          { action: 'destroy', slot: 'r1', backendKind: 'local-beam-gcloud', },
          { action: 'destroy', slot: 'r2', backendKind: 'local-beam-gcloud', },
        ],);
        expect(printed.filter(function lists(line: string,): boolean {
          return line.startsWith('listing after on the local-beam-gcloud backend: ');
        },),).toHaveLength(2,);
        expect(await standInCalls({ path: standIn.callsPath, },),).toEqual([
          JSON.stringify({ verb: 'list', args: ['--backend', 'local-beam-gcloud', 'list', '--prefix', 'qa-',], },),
          JSON.stringify({ verb: 'list', args: ['--backend', 'local-beam-gcloud', 'list', '--prefix', 'qb-',], },),
        ],);
      },
    }),
    it({
      name: 'runs an action in the branch worktree\'s rented-machine script with the resolved backend on its words and in its environment',
      fn: async () => {
        await using scratch = await createGateScratchDirectory({ prefix: 'branch-task-backend-', },);
        /**
         The branch worktree the task script stands in.
         */
        const worktree = join(scratch.path, 'worktree',);
        /**
         The file the stand-in rented-machine script records its own words and variable in.
         */
        const recordPath = join(scratch.path, 'task-record.json',);
        await writeFileAt({
          path: join(worktree, 'package/git-policy/cli/package.json',),
          text: '{"type":"module"}\n',
        },);
        await writeFileAt({
          path: join(worktree, 'package/git-policy/cli/bin/native-rented-machine.ts',),
          text: `import { writeFileSync } from 'node:fs'\nwriteFileSync(process.env.TASK_RECORD, JSON.stringify({ argv: process.argv.slice(2), MVM_BACKEND: process.env.MVM_BACKEND }))\n`,
        },);
        /**
         What the task's run answered.
         */
        const answer = await runRentedTaskInWorktree({
          worktree,
          backend: GUEST_BACKENDS['local-beam-gcloud'],
          action: 'check',
          slot: 'r1',
          machine: 'qa-r1',
          filterWords: ['a_filter',],
          environment: {
            ...environmentAFixtureChildMayInherit(),
            MVM_BACKEND: 'beam',
            TASK_RECORD: recordPath,
          },
        },);
        expect(answer.status,).toBe(0,);
        /**
         What the stand-in script recorded.
         */
        const recorded = JSON.parse(await readFile(recordPath, 'utf8',),) as {
          readonly argv: readonly string[];
          readonly MVM_BACKEND: string;
        };
        expect(recorded.argv,).toEqual(['check', '--backend', 'local-beam-gcloud', 'qa-r1', 'a_filter',],);
        expect(recorded.MVM_BACKEND,).toBe('local-beam-gcloud',);
      },
    }),
  ],
},);

await describe({
  name: 'native-rented-branch task pieces',
  children: [
    it({
      name: 'maps test:binary to test-binary and leaves the other actions alone',
      fn: async () => {
        expect(scriptActionOf({ action: 'test:binary', },),).toBe('test-binary',);
        expect(scriptActionOf({ action: 'test', },),).toBe('test',);
        expect(scriptActionOf({ action: 'check', },),).toBe('check',);
      },
    },),
    it({
      name: 'builds the scratch script\'s log file name from letters, slot, action and filters',
      fn: async () => {
        expect(stepNameSlugOf({ action: 'test:binary', },),).toBe('test-binary',);
        expect(filterSlugOf({ filterWords: ['A::b',], },),).toBe('-b',);
        expect(stepLogNameOf({
          backendKind: 'ovh',
          letters: 'qa',
          slot: 'r2',
          action: 'test',
          filterWords: ['',],
        },),).toBe('ovh-qa-r2-test-.log',);
      },
    },),
    it({
      name: 'reads the account-full test from quota words and from the create log tail',
      fn: async () => {
        expect(await accountIsFullOf({
          text: 'the provider said: quota exceeded\n',
          createLogPath: '/none',
        },),).toBe(true,);
        expect(await accountIsFullOf({
          text: 'processors are all in use\n',
          createLogPath: '/none',
        },),).toBe(true,);
        expect(await accountIsFullOf({
          text: 'step failed, see mvm-create.log\n',
          createLogPath: '/unused',
          readLog: async () => 'one\ntwo\ncreate step exited 1\n',
        },),).toBe(true,);
        expect(await accountIsFullOf({
          text: 'step failed, see mvm-create.log\n',
          createLogPath: '/unused',
          readLog: async () => 'failed: disk full\nthree\n',
        },),).toBe(false,);
        expect(await accountIsFullOf({
          text: 'nothing about the log\n',
          createLogPath: '/unused',
          readLog: async () => 'x\n',
        },),).toBe(false,);
      },
    },),
    it({
      name: 'reads a missing create log as no extra lines and propagates another read error',
      fn: async () => {
        /**
         The error a missing create log raises.
         */
        const missing = Object.assign(
          new Error('missing',),
          { code: 'ENOENT', },
        );
        expect(await accountIsFullOf({
          text: 'create step exited 1 mvm-create.log\n',
          createLogPath: '/unused',
          readLog: async () => {
            throw missing;
          },
        },),).toBe(true,);
        /**
         Another read failure.
         */
        const other = new Error('permission denied',);
        let caught: unknown;
        try {
          await accountIsFullOf({
            text: 'mvm-create.log\n',
            createLogPath: '/unused',
            readLog: async () => {
              throw other;
            },
          },);
        }
        catch (error) {
          caught = error;
        }
        expect(caught,).toBe(other,);
      },
    },),
    it({
      name: 'waits for publication with the scratch interval and gives up at its bound',
      fn: async () => {
        /**
         The fake clock's time.
         */
        const clock = { time: 0, };
        /**
         How many answers the remote gave before it named the commit.
         */
        const answers = [
          '',
          '',
          'abc',
        ];
        /**
         The sleeps the wait asked for.
         */
        const sleeps: number[] = [];
        await waitForPublishedOf({
          head: 'abc',
          readRemote: async () => answers.shift() ?? 'abc',
          sleep: async (milliseconds,) => {
            sleeps.push(milliseconds,);
            clock.time += milliseconds;
          },
          now: () => clock.time,
        },);
        expect(sleeps,).toEqual([
          PUBLISH_INTERVAL_MS,
          PUBLISH_INTERVAL_MS,
        ],);
        /**
         A remote that never answers with the commit.
         */
        const slowClock = { time: 0, };
        let caught: unknown;
        try {
          await waitForPublishedOf({
            head: 'abc',
            readRemote: async () => '',
            sleep: async (milliseconds,) => {
              slowClock.time += milliseconds;
            },
            now: () => slowClock.time,
          },);
        }
        catch (error) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(RentedMachineError,);
        expect((caught as Error).message,).toBe('the branch has not reached GitHub',);
      },
    },),
  ],
},);

await describe({
  name: 'native-rented-branch landing handoff',
  children: [
    it({
      name: 'chooses the source file when one exists or names the source path directly otherwise',
      fn: async () => {
        await using scratch = await createGateScratchDirectory({ prefix: 'branch-landing-words-', },);
        expect(await landingCommandWordsOf({ repositoryRoot: scratch.path, },),).toEqual([
          process.execPath,
          join(scratch.path, 'package/pi-shared/subagent-driver/src/land-a-finished-branch-onto-main-one-at-a-time.ts'),
        ],);
        /**
         The bin candidate's path.
         */
        const binCandidate = join(
          scratch.path,
          'package/pi-shared/subagent-driver/bin/land-a-finished-branch-onto-main-one-at-a-time.ts',
        );
        await writeFileAt({
          path: binCandidate,
          text: '// stand-in\n',
        },);
        expect(await landingCommandWordsOf({ repositoryRoot: scratch.path, },),).toEqual([
          process.execPath,
          binCandidate,
        ],);
        /**
         The src candidate's path, which wins over bin.
         */
        const srcCandidate = join(
          scratch.path,
          'package/pi-shared/subagent-driver/src/land-a-finished-branch-onto-main-one-at-a-time.ts',
        );
        await writeFileAt({
          path: srcCandidate,
          text: '// stand-in\n',
        },);
        expect(await landingCommandWordsOf({ repositoryRoot: scratch.path, },),).toEqual([
          process.execPath,
          srcCandidate,
        ],);
      },
    },),
    it({
      name: 'names the landing log beside the landing settings file',
      fn: async () => {
        expect(landingLogPathOf({ landSettingsPath: '/tmp/land.json', },),).toBe('/tmp/land.log',);
        expect(landingLogPathOf({ landSettingsPath: '/tmp/land.settings', },),).toBe('/tmp/land.settings.log',);
      },
    },),
    it({
      name: 'runs each landing settings file in order, masks and writes its log, and prints its summary',
      fn: async () => {
        await using scratch = await createGateScratchDirectory({ prefix: 'branch-landing-run-', },);
        /**
         The folder the landing settings files stand in.
         */
        const folder = join(
          scratch.path,
          'lands',
        );
        await mkdir(
          folder,
          { recursive: true, },
        );
        /**
         The printed lines.
         */
        const printed: string[] = [];
        /**
         Every landing command the runner was asked to start.
         */
        const started: { readonly program: string; readonly args: readonly string[]; readonly cwd: string }[] = [];
        /**
         Each answer the runner gives, in order.
         */
        const answers: GateCommandOutcome[] = [
          answerOf({
            stdout: 'bundles exit 0 qa-r1\nordinary\nLANDED fix/topic\n',
          },),
          answerOf({
            status: 2,
            stdout: 'RED one check\n',
            stderr: 'error: failed\n',
          },),
        ];
        /**
         The statuses the handoff answered with.
         */
        const statuses = await runLandingCalls({
          landEntries: [
            'one.json',
            'two.json',
          ],
          settingsDirectory: folder,
          repositoryRoot: scratch.path,
          landingCommand: [
            'landing-program',
            '--flag',
          ],
          environment: {
            PATH: '/usr/bin:/bin',
          },
          letters: 'qa',
          testLetters: 'qb',
          print: (line: string,) => {
            printed.push(line,);
          },
          runCommand: async (request,) => {
            started.push({
              program: request.program,
              args: request.args,
              cwd: request.cwd,
            },);
            return answers.shift() ?? answerOf({},);
          },
        },);
        expect(statuses,).toEqual([
          0,
          2,
        ],);
        expect(started,).toEqual([
          {
            program: 'landing-program',
            args: [
              '--flag',
              join(
                folder,
                'one.json',
              ),
            ],
            cwd: scratch.path,
          },
          {
            program: 'landing-program',
            args: [
              '--flag',
              join(
                folder,
                'two.json',
              ),
            ],
            cwd: scratch.path,
          },
        ],);
        expect(await readFile(join(
          folder,
          'one.log',
        ), 'utf8',),).toContain('<machine>',);
        expect(await readFile(join(
          folder,
          'one.log',
        ), 'utf8',),).not.toContain('qa-r1',);
        expect(await readFile(join(
          folder,
          'two.log',
        ), 'utf8',),).toContain('error: failed',);
        expect(printed,).toContain('== one.json',);
        expect(printed,).toContain('== two.json',);
        expect(printed.join('\n',),).toContain('LANDED fix/topic',);
        expect(printed.join('\n',),).toContain('RED one check',);
      },
    },),
    it({
      name: 'refuses a landing command with no program',
      fn: async () => {
        await using scratch = await createGateScratchDirectory({ prefix: 'branch-landing-empty-', },);
        let caught: unknown;
        try {
          await runLandingCalls({
            landEntries: ['one.json',],
            settingsDirectory: scratch.path,
            repositoryRoot: scratch.path,
            landingCommand: [],
            environment: {},
            letters: 'qa',
            testLetters: 'qb',
            print: () => {},
          },);
        }
        catch (error) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(RentedMachineError,);
      },
    },),
  ],
},);

await describe({
  name: 'native-rented-branch with injected steps',
  children: [
    it({
      name: 'runs every action on one machine in order, excuses a known failure and lands with a green run',
      fn: async () => {
        await using scratch = await createGateScratchDirectory({ prefix: 'branch-main-one-machine-', },);
        /**
         The throwaway repository.
         */
        const repo = await createRepository({ scratch: scratch.path, },);
        /**
         The settings file.
         */
        const { settingsPath, landSettingsPath, } = await writeBranchSettings({
          folder: scratch.path,
          settings: settingsOf({
            library: [
              'lib::one',
              'lib::two',
            ],
            program: ['bin::one',],
            lints: ['check', 'clippy',],
            known: ['^known::',],
          },),
        },);
        await using standIn = await emptyListStandIn();
        /**
         The environment the check's commands use.
         */
        const environment = fixtureEnvironmentOf({
          standIn,
          scratch: scratch.path,
        },);
        /**
         The printed lines.
         */
        const printed: string[] = [];
        /**
         Every rented task the injected runner was asked to run.
         */
        const calls: { readonly action: string; readonly slot: string; readonly machine: string; readonly filterWords: readonly string[]; readonly worktree: string }[] = [];
        /**
         The landing commands the handoff started.
         */
        const landed: { readonly program: string; readonly args: readonly string[] }[] = [];
        /**
         A fake clock that moves one second per call so the printed duration is deterministic.
         */
        const clock = { time: 0, };
        /**
         What the injected runner answers for each action.
         */
        const runner = async (request: {
          readonly action: string;
          readonly slot: string;
          readonly machine: string;
          readonly filterWords: readonly string[];
          readonly worktree: string;
        },): Promise<GateCommandOutcome> => {
          calls.push({
            action: request.action,
            slot: request.slot,
            machine: request.machine,
            filterWords: request.filterWords,
            worktree: request.worktree,
          },);
          if (request.action === 'test') {
            /**
             The failing line a known failure had.
             */
            const fail = '        FAIL [   1.000s] (1/1) crate known::a_test';
            return answerOf({
              status: 100,
              stdout: `${fail}\n${SUMMARY_LINE}\n`,
            },);
          }
          if ((request.action === 'test:binary') || (request.slot === 'r2')) {
            return answerOf({ stdout: `${SUMMARY_LINE}\n`, },);
          }
          return answerOf({},);
        };
        /**
         The status the check ended with.
         */
        const status = await main({
          argv: [settingsPath,],
          root: repo.mainPath,
          environment,
          landingCommand: [
            'landing-program',
          ],
          runRentedTask: runner,
          runLandingCommand: async (request,) => {
            landed.push({
              program: request.program,
              args: request.args,
            },);
            return answerOf({ stdout: 'bundles exit 0 \nLANDED fix/topic\n', },);
          },
          print: (line: string,) => {
            printed.push(line,);
          },
          now: () => {
            clock.time += 1_000;
            return clock.time;
          },
          sleep: async () => {},
          logDirectory: join(
            scratch.path,
            'step-logs',
          ),
        },);
        expect(status,).toBe(0,);
        expect(calls.map(function actionOf(call,) {
          return `${call.slot}:${call.action}:${call.filterWords.join('|',)}`;
        },),).toEqual([
          'r1:check:',
          'r1:clippy:',
          'r1:test:lib::one',
          'r1:test:lib::two',
          'r1:test:binary:bin::one',
          'r1:destroy:',
          'r2:destroy:',
        ],);
        expect(calls[0]?.machine,).toBe('qa-r1',);
        expect(landed,).toEqual([
          {
            program: 'landing-program',
            args: [landSettingsPath,],
          },
        ],);
        expect(printed.join('\n',),).toContain('r1 test lib::one | exit 100',);
        expect(printed.join('\n',),).toContain('failed and known: 1',);
        expect(printed.join('\n',),).toContain('LANDED fix/topic',);
        expect(printed.join('\n',),).toContain('a worktree made for the branch: exit 0',);
        expect(printed.join('\n',),).toContain('the worktree made for the branch: remove exit 0',);
        expect(printed.join('\n',),).toContain('destroy r1 exit 0',);
        expect(printed.filter(function listing(line: string,): boolean {
          return line.startsWith('listing after on the ovh backend: ',);
        },),).toHaveLength(2,);
        expect(await readFile(landSettingsPath.replace('.json', '.log',), 'utf8',),).toContain('LANDED fix/topic',);
      },
    },),
    it({
      name: 'runs lints on the first machine and tests on the second when one machine is not asked for',
      fn: async () => {
        await using scratch = await createGateScratchDirectory({ prefix: 'branch-main-two-machines-', },);
        /**
         The throwaway repository.
         */
        const repo = await createRepository({ scratch: scratch.path, },);
        /**
         The settings file.
         */
        const { settingsPath, } = await writeBranchSettings({
          folder: scratch.path,
          settings: settingsOf({
            lints: ['check',],
            library: [''],
            program: [''],
            'one machine': false,
          },),
        },);
        await using standIn = await emptyListStandIn();
        /**
         The slots each action ran on, keyed by action and filter.
         */
        const slots = new Map<string, string>();
        /**
         The status the check ended with.
         */
        const status = await main({
          argv: [settingsPath,],
          root: repo.mainPath,
          environment: fixtureEnvironmentOf({
            standIn,
            scratch: scratch.path,
          },),
          landingCommand: ['landing-program',],
          runRentedTask: async (request,) => {
            slots.set(`${request.action}:${request.filterWords.join('|',)}`, request.slot,);
            if (request.action.startsWith('test',))
              return answerOf({ stdout: `${SUMMARY_LINE}\n`, },);
            return answerOf({},);
          },
          runLandingCommand: async () => answerOf({},),
          print: () => {},
          now: Date.now,
          sleep: async () => {},
          logDirectory: join(
            scratch.path,
            'step-logs',
          ),
        },);
        expect(status,).toBe(0,);
        expect(slots.get('check:',),).toBe('r1',);
        expect(slots.get('test:',),).toBe('r2',);
        expect(slots.get('test:binary:',),).toBe('r2',);
      },
    },),
    it({
      name: 'does not land when a test names a new failure, and still destroys and removes the made worktree',
      fn: async () => {
        await using scratch = await createGateScratchDirectory({ prefix: 'branch-main-red-', },);
        /**
         The throwaway repository.
         */
        const repo = await createRepository({ scratch: scratch.path, },);
        /**
         The settings file.
         */
        const { settingsPath, } = await writeBranchSettings({
          folder: scratch.path,
          settings: settingsOf({
            library: [''],
          },),
        },);
        await using standIn = await emptyListStandIn();
        /**
         The printed lines.
         */
        const printed: string[] = [];
        /**
         The actions the runner was asked to run.
         */
        const actions: string[] = [];
        /**
         Whether any landing command was started.
         */
        const landed = { called: false, };
        /**
         The status the check ended with.
         */
        const status = await main({
          argv: [settingsPath,],
          root: repo.mainPath,
          environment: fixtureEnvironmentOf({
            standIn,
            scratch: scratch.path,
          },),
          landingCommand: ['landing-program',],
          runRentedTask: async (request,) => {
            actions.push(request.action,);
            if (request.action === 'test') {
              return answerOf({
                status: 100,
                stdout: '        FAIL [   1.000s] (1/1) crate a::new_failure\n     Summary [   1.000s] 1 test run: 0 passed, 1 failed\n',
              },);
            }
            return answerOf({},);
          },
          runLandingCommand: async () => {
            landed.called = true;
            return answerOf({},);
          },
          print: (line: string,) => {
            printed.push(line,);
          },
          now: Date.now,
          sleep: async () => {},
          logDirectory: join(
            scratch.path,
            'step-logs',
          ),
        },);
        expect(status,).toBe(1,);
        expect(landed.called,).toBe(false,);
        expect(actions,).toEqual([
          'test',
          'destroy',
          'destroy',
        ],);
        expect(printed,).toContain('NOT LANDED, red at Beam: [(\'test\', \'\')]',);
        expect(printed.join('\n',),).toContain('a::new_failure',);
        expect(printed.join('\n',),).toContain('the worktree made for the branch: remove exit 0',);
        expect(await readFile(join(
          scratch.path,
          'step-logs',
          'ovh-qa-r1-test-.log',
        ), 'utf8',),).toContain('a::new_failure',);
      },
    },),
    it({
      name: 'refuses a test step that ran no test even when it exited zero',
      fn: async () => {
        await using scratch = await createGateScratchDirectory({ prefix: 'branch-main-no-tests-', },);
        /**
         The throwaway repository.
         */
        const repo = await createRepository({ scratch: scratch.path, },);
        /**
         The settings file.
         */
        const { settingsPath, } = await writeBranchSettings({
          folder: scratch.path,
          settings: settingsOf({
            library: [''],
          },),
        },);
        await using standIn = await emptyListStandIn();
        /**
         Whether any landing command was started.
         */
        const landed = { called: false, };
        /**
         The status the check ended with.
         */
        const status = await main({
          argv: [settingsPath,],
          root: repo.mainPath,
          environment: fixtureEnvironmentOf({
            standIn,
            scratch: scratch.path,
          },),
          landingCommand: ['landing-program',],
          runRentedTask: async () => answerOf({ stdout: 'nothing ran\n', },),
          runLandingCommand: async () => {
            landed.called = true;
            return answerOf({},);
          },
          print: () => {},
          now: Date.now,
          sleep: async () => {},
          logDirectory: join(
            scratch.path,
            'step-logs',
          ),
        },);
        expect(status,).toBe(1,);
        expect(landed.called,).toBe(false,);
      },
    },),
    it({
      name: 'waits while the account is full, prints one wait line, and runs the step again',
      fn: async () => {
        await using scratch = await createGateScratchDirectory({ prefix: 'branch-main-wait-', },);
        /**
         The throwaway repository.
         */
        const repo = await createRepository({ scratch: scratch.path, },);
        /**
         The settings file.
         */
        const { settingsPath, } = await writeBranchSettings({
          folder: scratch.path,
          settings: settingsOf({ lints: ['check',], },),
        },);
        await using standIn = await emptyListStandIn();
        /**
         The fake clock.
         */
        const clock = { time: 0, };
        /**
         The sleeps the wait asked for.
         */
        const sleeps: number[] = [];
        /**
         The printed lines.
         */
        const printed: string[] = [];
        /**
         How many times the check action was asked for.
         */
        const attempts = { count: 0, };
        /**
         The status the check ended with.
         */
        const status = await main({
          argv: [settingsPath,],
          root: repo.mainPath,
          environment: fixtureEnvironmentOf({
            standIn,
            scratch: scratch.path,
          },),
          landingCommand: ['landing-program',],
          runRentedTask: async (request,) => {
            if (request.action === 'check') {
              attempts.count += 1;
              if (attempts.count === 1)
                return answerOf({
                  status: 1,
                  stderr: 'quota exceeded\n',
                },);
            }
            return answerOf({},);
          },
          runLandingCommand: async () => answerOf({},),
          print: (line: string,) => {
            printed.push(line,);
          },
          now: () => clock.time,
          sleep: async (milliseconds,) => {
            sleeps.push(milliseconds,);
            clock.time += milliseconds;
          },
          logDirectory: join(
            scratch.path,
            'step-logs',
          ),
        },);
        expect(status,).toBe(0,);
        expect(attempts.count,).toBe(2,);
        expect(sleeps,).toEqual([60_000,],);
        expect(printed.filter(function waits(line: string,): boolean {
          return line.includes('waits for a machine: the account is full',);
        },),).toHaveLength(1,);
      },
    },),
    it({
      name: 'does not land when the listing after the destroys names a machine or cannot be read',
      fn: async () => {
        await using scratch = await createGateScratchDirectory({ prefix: 'branch-main-leftover-', },);
        /**
         The throwaway repository.
         */
        const repo = await createRepository({ scratch: scratch.path, },);
        /**
         The settings file.
         */
        const { settingsPath, } = await writeBranchSettings({
          folder: scratch.path,
          settings: settingsOf({},),
        },);
        await using standIn = await createMvmStandIn({
          answers: {
            list: [
              {
                status: 0,
                stdout: 'qa-r1 active\n',
              },
              {
                status: 0,
                stdout: '',
              },
            ],
          },
        },);
        /**
         Whether any landing command was started.
         */
        const landed = { called: false, };
        /**
         The printed lines.
         */
        const printed: string[] = [];
        /**
         The status the check ended with.
         */
        const status = await main({
          argv: [settingsPath,],
          root: repo.mainPath,
          environment: fixtureEnvironmentOf({
            standIn,
            scratch: scratch.path,
          },),
          landingCommand: ['landing-program',],
          runRentedTask: async () => answerOf({},),
          runLandingCommand: async () => {
            landed.called = true;
            return answerOf({},);
          },
          print: (line: string,) => {
            printed.push(line,);
          },
          now: Date.now,
          sleep: async () => {},
          logDirectory: join(
            scratch.path,
            'step-logs',
          ),
        },);
        expect(status,).toBe(1,);
        expect(landed.called,).toBe(false,);
        expect(printed,).toContain('NOT LANDED, the listing after the destroys did not prove the machines of the round gone',);
        expect(printed.join('\n',),).toContain('listing after on the ovh backend: <machine> active',);
      },
    },),
    it({
      name: 'destroys and removes the made worktree even when a step throws',
      fn: async () => {
        await using scratch = await createGateScratchDirectory({ prefix: 'branch-main-throw-', },);
        /**
         The throwaway repository.
         */
        const repo = await createRepository({ scratch: scratch.path, },);
        /**
         The settings file.
         */
        const { settingsPath, } = await writeBranchSettings({
          folder: scratch.path,
          settings: settingsOf({ lints: ['check',], },),
        },);
        await using standIn = await emptyListStandIn();
        /**
         The actions the runner was asked for before the step threw.
         */
        const actions: string[] = [];
        let caught: unknown;
        try {
          await main({
            argv: [settingsPath,],
            root: repo.mainPath,
            environment: fixtureEnvironmentOf({
              standIn,
              scratch: scratch.path,
            },),
            landingCommand: ['landing-program',],
            runRentedTask: async (request,) => {
              actions.push(request.action,);
              if (request.action === 'check')
                throw new Error('step exploded',);
              return answerOf({},);
            },
            print: () => {},
            now: Date.now,
            sleep: async () => {},
            logDirectory: join(
              scratch.path,
              'step-logs',
            ),
          },);
        }
        catch (error) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(Error,);
        expect(actions,).toEqual([
          'check',
          'destroy',
          'destroy',
        ],);
        /**
         The worktree listing after the failed run.
         */
        const listed = await gitIn({
          cwd: repo.mainPath,
          args: [
            'worktree',
            'list',
            '--porcelain',
          ],
        },);
        expect(listed.stdout.split('\n\n',).filter(function hasText(block: string,): boolean {
          return block.trim().length > 0;
        },),).toHaveLength(1,);
      },
    },),
    it({
      name: 'refuses a standing worktree with uncommitted changes before any step',
      fn: async () => {
        await using scratch = await createGateScratchDirectory({ prefix: 'branch-main-dirty-', },);
        /**
         The throwaway repository.
         */
        const repo = await createRepository({ scratch: scratch.path, },);
        /**
         The branch worktree standing before the check runs.
         */
        const standing = join(
          repo.mainPath,
          '.claude',
          'worktrees',
          'standing-topic',
        );
        await mkdir(
          dirname(standing,),
          { recursive: true, },
        );
        await gitIn({
          cwd: repo.mainPath,
          args: [
            'worktree',
            'add',
            standing,
            repo.branch,
          ],
        },);
        await writeFile(
          join(
            standing,
            'uncommitted.txt',
          ),
          'dirty\n',
        );
        /**
         The settings file.
         */
        const { settingsPath, } = await writeBranchSettings({
          folder: scratch.path,
          settings: settingsOf({ lints: ['check',], },),
        },);
        await using standIn = await emptyListStandIn();
        let caught: unknown;
        try {
          await main({
            argv: [settingsPath,],
            root: repo.mainPath,
            environment: fixtureEnvironmentOf({
              standIn,
              scratch: scratch.path,
            },),
            landingCommand: ['landing-program',],
            runRentedTask: async () => answerOf({},),
            print: () => {},
            now: Date.now,
            sleep: async () => {},
            logDirectory: join(
              scratch.path,
              'step-logs',
            ),
          },);
        }
        catch (error) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(RentedMachineError,);
        expect((caught as Error).message,).toContain('uncommitted',);
      },
    },),
  ],
},);

await describe({
  name: 'native-rented-branch against the package\'s stand-in backend',
  children: [
    it({
      name: 'runs the branch worktree\'s rented code for every step, destroys both prefixes, lists them and hands the branch to landing',
      fn: async () => {
        await using scratch = await createGateScratchDirectory({ prefix: 'branch-main-standin-', },);
        await using standIn = await createMvmStandIn({
          answers: {
            list: [{ status: 0, stdout: '', },],
            exec: [{ status: 0, },],
            push: [{ status: 0, },],
          },
        },);
        /**
         The branch commit's files, whose rented-machine script is a delegate to the real module with a fixed call token.
         */
        const repo = await createRepository({
          scratch: scratch.path,
          files: {
            'package/git-policy/cli/package.json': '{"type":"module"}\n',
            'package/git-policy/cli/bin/native-rented-machine.ts': delegateSourceOf(),
          },
        },);
        await Promise.all([
          writeFile(join(standIn.machineFiles, 'rented-action-check-fixture.log',), 'DONE=0\n',),
          writeFile(join(standIn.machineFiles, 'rented-action-clippy-fixture.log',), 'DONE=0\n',),
          writeFile(join(standIn.machineFiles, 'rented-action-test-fixture.log',), `${SUMMARY_LINE}\nDONE=0\n`,),
          writeFile(join(standIn.machineFiles, 'rented-action-test-binary-fixture.log',), `${SUMMARY_LINE}\nDONE=0\n`,),
        ],);
        /**
         The settings and landing files.
         */
        const { settingsPath, landSettingsPath, } = await writeBranchSettings({
          folder: scratch.path,
          settings: settingsOf({
            lints: ['check', 'clippy',],
            library: [''],
            program: [''],
            'one machine': false,
          },),
        },);
        /**
         The stand-in landing command.
         */
        const landing = await landingStandInOf({ scratch: scratch.path, },);
        /**
         The printed lines.
         */
        const printed: string[] = [];
        /**
         The folder the delegate keeps its own rented-machine logs in.
         */
        const rentedLogs = join(
          scratch.path,
          'rented-logs',
        );
        /**
         The status the check ended with.
         */
        const status = await main({
          argv: [settingsPath,],
          root: repo.mainPath,
          environment: {
            ...fixtureEnvironmentOf({
              standIn,
              scratch: scratch.path,
            },),
            MVM_BRANCH_LOG_DIR: rentedLogs,
          },
          landingCommand: landing.command,
          print: (line: string,) => {
            printed.push(line,);
          },
          now: Date.now,
          sleep: async () => {},
          logDirectory: join(
            scratch.path,
            'step-logs',
          ),
        },);
        expect(status,).toBe(0,);
        /**
         The whole printed output.
         */
        const output = printed.join('\n',);
        expect(output,).toContain('a worktree made for the branch: exit 0',);
        expect(output,).toContain('main into the branch: exit 0',);
        expect(output,).toContain('pushed the branch: exit 0',);
        expect(output,).toContain('the branch is on GitHub',);
        expect(output,).toContain('r1 check | exit 0',);
        expect(output,).toContain('r1 clippy | exit 0',);
        expect(output,).toContain('r2 test  | exit 0',);
        expect(output,).toContain('r2 test:binary  | exit 0',);
        expect(output,).toContain('Summary [  24.057s] 290 tests run: 290 passed, 12356 skipped',);
        expect(output,).toContain('destroy r1 exit 0',);
        expect(output,).toContain('destroy r2 exit 0',);
        expect(printed.filter(function listing(line: string,): boolean {
          return line.startsWith('listing after on the ovh backend: ',);
        },),).toHaveLength(2,);
        expect(output,).toContain('== land-fixture.json',);
        expect(output,).toContain('LANDED fix/topic',);
        expect(output,).toContain('the worktree made for the branch: remove exit 0',);
        /**
         The mask applied to a kept step log.
         */
        const checkLog = await readFile(join(
          scratch.path,
          'step-logs',
          'ovh-qa-r1-check-.log',
        ), 'utf8',);
        expect(checkLog,).toContain('<machine>',);
        expect(checkLog,).not.toContain('qa-r1',);
        expect(checkLog,).not.toContain('qb-r2',);
        /**
         The landing log and the mark the landing stand-in left.
         */
        expect(await readFile(landSettingsPath.replace('.json', '.log',), 'utf8',),).toContain('LANDED fix/topic',);
        await access(`${landSettingsPath}.ran`,);
        /**
         The recipe's create step ran for both machine prefixes.
         */
        const recipeCalls = (await standInCalls({ path: standIn.recipeCallsPath, },))
          .map(function wordsOf(line: string,): readonly string[] {
            return JSON.parse(line,) as readonly string[];
          },);
        /**
         The machine name each recipe step was given.
         */
        const createdNames = recipeCalls.map(function nameOf(words: readonly string[],): string {
          /**
           Where the recipe's `--name` flag stands.
           */
          const at = words.indexOf('--name',);
          return at === (-1) ? '' : (words[at + 1] ?? '');
        },);
        expect(createdNames,).toContain('qa-r1',);
        expect(createdNames,).toContain('qb-r2',);
        /**
         The branch reached the bare origin.
         */
        const remote = await gitIn({
          cwd: repo.mainPath,
          args: [
            'ls-remote',
            'origin',
            `refs/heads/${repo.branch}`,
          ],
        },);
        /**
         The commit the branch carries in the main checkout.
         */
        const head = await gitIn({
          cwd: repo.mainPath,
          args: [
            'rev-parse',
            repo.branch,
          ],
        },);
        expect(remote.stdout.slice(0, 40,),).toBe(head.stdout.slice(0, 40,),);
        /**
         The worktree the check made is gone again.
         */
        const listed = await gitIn({
          cwd: repo.mainPath,
          args: [
            'worktree',
            'list',
            '--porcelain',
          ],
        },);
        expect(listed.stdout.split('\n\n',).filter(function hasText(block: string,): boolean {
          return block.trim().length > 0;
        },),).toHaveLength(1,);
      },
    },),
  ],
},);
