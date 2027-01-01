/**
 Controls for a typed `exec` in a machine `run-commit` made: this computer's own
 record names its command account, so the typed command starts in that account
 and checkout while mvm's own calls to the same machine stay unchanged.

 Every provider answer comes from the stand-ins; nothing here is a claim about
 what a provider or its guest does.

 @module
 */

import {
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';
import spawn, { SubprocessError, } from 'nano-spawn';

import {
  askBeamMachine,
  beamPull,
  commandInRunCommitMachineOf,
  NO_RUN_COMMIT_COMMAND_USER,
  RUN_COMMIT_REPOSITORY_DIR,
  runCommitCommandUserForPortOf,
  wordsInRunCommitMachineOf,
} from '../dist/final/node/index.mjs';
import {
  checkedSandboxEnvironment,
  createSandbox,
  MVM_UNDER_TEST,
  runCli,
  writeExecutable,
  type Sandbox,
} from './fixture.cli-harness.ts';
import {
  beamCalls,
  beamEnv,
  prepareBeamWorld,
  standInMachine,
  type WorldMachine,
} from './backend/beam/fixture.beam-world.ts';
import {
  it,
} from './fixture.test-limits.ts';
import {
  finishedInTime,
} from './fixture.wait-with-an-end.ts';

//region Fixtures

/**
 Machine name commands take.
 */
const NAME = 'dev';

/**
 Full machine name the Beam stand-in knows the machine by.
 */
const FULL_NAME = `mvm-${NAME}`;

/**
 Environment variable naming the provider-record folder.
 */
const RECORDS_ENV = 'MVM_PROVIDER_RECORDS_DIR';

/**
 One record field set the cases vary.
 */
type RecordFields = {
  readonly commandUser?: string;
  readonly name?: string;
  readonly provider?: string;
};

/**
 Writes one provider record under the sandbox's home and answers the folder
 holding it.

 @param sandbox - sandbox holding the record folder
 @param fields - fields this case names

 @returns the provider-record folder
 */
async function writeProviderRecord(
  sandbox: Sandbox,
  fields: RecordFields = {},
): Promise<string> {
  /**
   Folder holding this case's records.
   */
  const folder = join(
    sandbox.home,
    'provider-records',
  );
  await mkdir(
    folder,
    { recursive: true, },
  );
  /**
   Record name.
   */
  const name = fields.name ?? NAME;
  /**
   Parsed record written as JSON.
   */
  const record: Record<string, unknown> = {
    attempt: 'attempt-1',
    createdAt: '2027-01-01T12:00:00+00:00',
    name,
    pid: 1,
    processStart: '1',
    provider: fields.provider ?? 'beam',
    state: 'ready',
    version: 1,
  };
  if (fields.commandUser !== undefined)
    record.commandUser = fields.commandUser;
  await writeFile(
    join(
      folder,
      `${name}.json`,
    ),
    JSON.stringify(record,),
  );
  return folder;
}

/**
 One running Beam machine the stand-in holds.

 @returns the machine record
 */
function beamMachine(): WorldMachine {
  return standInMachine({
    memoryGiB: 4,
    name: FULL_NAME,
    tier: 'spot',
    vcpus: 2,
  },);
}

/**
 Sets several environment variables for one disposable scope.

 @param values - variables to set

 @returns disposable restoring every variable
 */
function withEnvironment(values: Readonly<Record<string, string>>,): Disposable {
  /**
   Actions restoring every variable.
   */
  const restore: (() => void)[] = [];
  for (const [name, value,] of Object.entries(values,)) {
    /**
     Value the variable held before this scope.
     */
    const prior = process.env[name];
    process.env[name] = value;
    restore.push(function restoreOne() {
      if (prior === undefined)
        Reflect.deleteProperty(
          process.env,
          name,
        );
      else
        process.env[name] = prior;
    },);
  }
  return {
    [Symbol.dispose]() {
      for (const action of restore) action();
    },
  };
}

/**
 Answer of one command this case started.

 @param args - words after the built `mvm`
 @param env - environment the child receives
 @param input - text handed to its standard input, when any

 @returns exit status and both streams
 */
async function runMvm({
  args,
  env,
  input,
}: {
  readonly args: readonly string[];
  readonly env: Readonly<Record<string, string>>;
  readonly input?: string;
},
) {
  /**
   Child process carrying the command.
   */
  const running = spawn(
    MVM_UNDER_TEST.program,
    [
      ...MVM_UNDER_TEST.words,
      ...args,
    ],
    {
      env,
      ...(input === undefined ? {} : { input, }),
    },
  );
  try {
    /**
     What the child answered.
     */
    const result = await finishedInTime({ running, },);
    return {
      exitCode: 0,
      stderr: result.stderr,
      stdout: result.stdout,
    };
  }
  catch (error: unknown) {
    if (!(error instanceof SubprocessError))
      throw error;
    return {
      exitCode: error.exitCode ?? 1,
      stderr: error.stderr,
      stdout: error.stdout,
    };
  }
}

/**
 Answer of one shell line this case ran.

 @param line - shell line to run

 @returns exit status and standard error
 */
async function runShellLine(line: string,) {
  try {
    /**
     What the shell answered.
     */
    const result = await finishedInTime({
      running: spawn(
        '/bin/sh',
        ['-c', line,],
      ),
    },);
    return {
      exitCode: 0,
      stderr: result.stderr,
      stdout: result.stdout,
    };
  }
  catch (error: unknown) {
    if (!(error instanceof SubprocessError))
      throw error;
    return {
      exitCode: error.exitCode ?? 1,
      stderr: error.stderr,
      stdout: error.stdout,
    };
  }
}

//endregion Fixtures

await describe({
  name: '',
  concurrency: 1,
  children: [
    describe({
      name: 'typed exec in a run-commit machine',
      children: [
        it({
          name: 'Beam sends the wrapped line and passes the exit status and streams through',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            /**
             Beam stand-in state.
             */
            const state = await prepareBeamWorld({
              machines: { [FULL_NAME]: beamMachine(), },
              sandbox,
              scenario: {
                execReply: {
                  exit_code: 7,
                  stderr: 'beam-err\n',
                  stdout: 'beam-out\n',
                },
              },
            },);
            /**
             Provider-record folder holding a root account.
             */
            const records = await writeProviderRecord(
              sandbox,
              { commandUser: 'root', provider: 'beam', },
            );
            /**
             What the typed command answered.
             */
            const result = await runCli({
              args: [
                'exec',
                NAME,
                '--',
                'id --user --name; pwd',
              ],
              backendWords: [
                '--backend',
                'beam',
              ],
              env: {
                ...beamEnv({ state, }),
                [RECORDS_ENV]: records,
              },
              sandbox,
            },);
            expect(result.exitCode,).toBe(7,);
            expect(result.stdout,).toContain('beam-out',);
            expect(result.stderr,).toContain('beam-err',);
            /**
             Calls the Beam stand-in recorded.
             */
            const calls = await beamCalls({ state, });
            expect(calls,).toHaveLength(1,);
            /**
             Words of the only call.
             */
            const [call,] = calls;
            /**
             The call as one line, for the wrapper and its message.
             */
            const sent = (call ?? []).join(' ',);
            expect(sent,).toContain('vm exec',);
            expect(sent,).toContain(RUN_COMMIT_REPOSITORY_DIR,);
            expect(sent,).toContain(`mvm cannot run the command as root in ${RUN_COMMIT_REPOSITORY_DIR}: the checkout is missing`,);
            expect(sent,).toContain('sudo --non-interactive',);
            expect(sent,).toContain('id --user --name; pwd',);
          },
        },),
        it({
          name: 'names the normal account a record names and its checkout',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            /**
             Beam stand-in state.
             */
            const state = await prepareBeamWorld({
              machines: { [FULL_NAME]: beamMachine(), },
              sandbox,
            },);
            /**
             Provider-record folder holding the normal account.
             */
            const records = await writeProviderRecord(
              sandbox,
              { commandUser: 'ubuntu', provider: 'beam', },
            );
            await runCli({
              args: [
                'exec',
                NAME,
                '--',
                'pwd',
              ],
              backendWords: [
                '--backend',
                'beam',
              ],
              env: {
                ...beamEnv({ state, }),
                [RECORDS_ENV]: records,
              },
              sandbox,
            },);
            /**
             Calls the Beam stand-in recorded.
             */
            const calls = await beamCalls({ state, });
            /**
             The call as one line.
             */
            const sent = (calls[0] ?? []).join(' ',);
            expect(sent,).toContain(`mvm cannot run the command as ubuntu in ${RUN_COMMIT_REPOSITORY_DIR}`,);
            expect(sent,).toContain('runuser --user ubuntu',);
          },
        },),
        it({
          name: 'leaves a machine with no record alone',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            /**
             Beam stand-in state.
             */
            const state = await prepareBeamWorld({
              machines: { [FULL_NAME]: beamMachine(), },
              sandbox,
            },);
            /**
             Provider-record folder with no record.
             */
            const records = join(
              sandbox.home,
              'provider-records',
            );
            await runCli({
              args: [
                'exec',
                NAME,
                '--',
                'uname -a',
              ],
              backendWords: [
                '--backend',
                'beam',
              ],
              env: {
                ...beamEnv({ state, }),
                [RECORDS_ENV]: records,
              },
              sandbox,
            },);
            /**
             Calls the Beam stand-in recorded.
             */
            const calls = await beamCalls({ state, });
            expect(calls,).toHaveLength(1,);
            /**
             The call as one line.
             */
            const sent = (calls[0] ?? []).join(' ',);
            expect(sent,).not.toContain('mvm_checkout',);
            expect(calls[0]?.at(-1,),).toBe('uname -a',);
          },
        },),
        it({
          name: 'leaves a record without an account alone',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            /**
             Beam stand-in state.
             */
            const state = await prepareBeamWorld({
              machines: { [FULL_NAME]: beamMachine(), },
              sandbox,
            },);
            /**
             Provider-record folder holding a record with no account.
             */
            const records = await writeProviderRecord(
              sandbox,
              { provider: 'beam', },
            );
            await runCli({
              args: [
                'exec',
                NAME,
                '--',
                'uname -a',
              ],
              backendWords: [
                '--backend',
                'beam',
              ],
              env: {
                ...beamEnv({ state, }),
                [RECORDS_ENV]: records,
              },
              sandbox,
            },);
            /**
             Calls the Beam stand-in recorded.
             */
            const calls = await beamCalls({ state, });
            expect(calls,).toHaveLength(1,);
            /**
             The call as one line.
             */
            const sent = (calls[0] ?? []).join(' ',);
            expect(sent,).not.toContain('mvm_checkout',);
            expect(calls[0]?.at(-1,),).toBe('uname -a',);
          },
        },),
        it({
          name: 'Podman sends the wrapped line and still forwards standard input and the exit status',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            /**
             Calls the custom Podman stand-in writes.
             */
            const callsFile = join(
              sandbox.home,
              'podman-calls.jsonl',
            );
            await writeExecutable({
              body: [
                "import { appendFileSync } from 'node:fs';",
                "const chunks = [];",
                "for await (const chunk of process.stdin) chunks.push(chunk);",
                `appendFileSync(${JSON.stringify(callsFile,)}, JSON.stringify(process.argv.slice(2)) + '\\n');`,
                "process.stdout.write(Buffer.concat(chunks));",
                String.raw`process.stderr.write('pod-err\n');`,
                'process.exitCode = 7;',
              ].join('\n',),
              name: 'podman',
              sandbox,
            },);
            /**
             Provider-record folder holding a root account.
             */
            const records = await writeProviderRecord(
              sandbox,
              { commandUser: 'root', provider: 'podman', },
            );
            /**
             What the typed command answered.
             */
            const result = await runMvm({
              args: [
                '--backend',
                'podman',
                'exec',
                '--stdin',
                NAME,
                '--',
                'cat',
              ],
              env: {
                ...checkedSandboxEnvironment({
                  env: {
                    [RECORDS_ENV]: records,
                    MVM_PODMAN_COMMAND: JSON.stringify([join(sandbox.bin, 'podman',),],),
                  },
                  home: sandbox.home,
                },),
                PATH: sandbox.bin,
              },
              input: 'typed-input',
            },);
            expect(result.exitCode,).toBe(7,);
            expect(result.stdout,).toBe('typed-input',);
            expect(result.stderr,).toContain('pod-err',);
            /**
             Calls the stand-in recorded.
             */
            const lines = (await readFile(callsFile, 'utf8',)).trim()
              .split('\n',)
              .map(function parse(line,): readonly string[] {
                return JSON.parse(line,) as readonly string[];
              },);
            expect(lines,).toHaveLength(1,);
            /**
             Arguments of the only call.
             */
            const call = lines[0] ?? [];
            expect(call.slice(
              0,
              4,
            ),).toEqual(['exec', FULL_NAME, '/bin/sh', '-c',],);
            /**
             Line the container's shell reads.
             */
            const sent = call[4] ?? '';
            expect(sent,).toContain(RUN_COMMIT_REPOSITORY_DIR,);
            expect(sent,).toContain(`mvm cannot run the command as root in ${RUN_COMMIT_REPOSITORY_DIR}: the checkout is missing`,);
            expect(sent,).toContain("sh -c 'cat'",);
          },
        },),
      ],
    },),
    describe({
      name: 'run-commit command context',
      children: [
        it({
          name: 'names an account only for a port using the shared POSIX scripts',
          fn: async () => {
            expect(runCommitCommandUserForPortOf({
              asNormalUser: false,
              port: {},
            },),).toBe('root',);
            expect(runCommitCommandUserForPortOf({
              asNormalUser: true,
              port: {},
            },),).toBe('ubuntu',);
            expect(runCommitCommandUserForPortOf({
              asNormalUser: false,
              port: { guestPathStyle: 'windows', },
            },),).toBe(NO_RUN_COMMIT_COMMAND_USER,);
            expect(runCommitCommandUserForPortOf({
              asNormalUser: false,
              port: {
                guestScriptsOf() {
                  return {
                    commandScript: '',
                    script: '',
                    setupScript: '',
                  };
                },
              },
            },),).toBe(NO_RUN_COMMIT_COMMAND_USER,);
          },
        },),
        it({
          name: 'turns the caller words into the shell line before wrapping it',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            /**
             Provider-record folder holding a root account.
             */
            const records = await writeProviderRecord(
              sandbox,
              { commandUser: 'root', provider: 'beam', },
            );
            using _environment = withEnvironment({ [RECORDS_ENV]: records, },);
            /**
             Words this call hands the provider.
             */
            const words = await wordsInRunCommitMachineOf({
              name: NAME,
              words: ['uname', '-a',],
            },);
            expect(words,).toEqual([commandInRunCommitMachineOf({
              command: `'uname' '-a'`,
              context: {
                directory: RUN_COMMIT_REPOSITORY_DIR,
                user: 'root',
              },
            },),],);
          },
        },),
        it({
          name: 'names the missing checkout and the account it could not become',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            /**
             Folder inside the sandbox that holds no checkout.
             */
            const missing = join(
              sandbox.home,
              'gone-checkout',
            );
            /**
             What running the wrapped line printed.
             */
            const result = await runShellLine(commandInRunCommitMachineOf({
              command: 'pwd',
              context: {
                directory: missing,
                user: 'ubuntu',
              },
            },),);
            expect(result.exitCode,).toBe(1,);
            expect(result.stderr,).toContain(`mvm cannot run the command as ubuntu in ${missing}: the checkout is missing`,);
            expect(result.stderr,).toContain('the checkout is owned by',);
          },
        },),
      ],
    },),
    describe({
      name: 'mvm calls into the machine itself',
      children: [
        it({
          name: 'pulling a file sends the raw command for a recorded machine',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            /**
             Beam stand-in state holding an empty file.
             */
            const state = await prepareBeamWorld({
              machines: { [FULL_NAME]: beamMachine(), },
              sandbox,
              scenario: {
                fileContents: { '/root/file': '', },
              },
            },);
            /**
             Provider-record folder holding a root account.
             */
            const records = await writeProviderRecord(
              sandbox,
              { commandUser: 'root', provider: 'beam', },
            );
            using _environment = withEnvironment({
              ...beamEnv({ state, }),
              [RECORDS_ENV]: records,
            },);
            await beamPull({
              guestPath: '/root/file',
              name: NAME,
            },);
            /**
             Calls the Beam stand-in recorded.
             */
            const calls = await beamCalls({ state, });
            expect(calls,).toHaveLength(1,);
            /**
             The call as one line.
             */
            const sent = (calls[0] ?? []).join(' ',);
            expect(sent,).toContain('stat --format=%s -- /root/file',);
            expect(sent,).not.toContain('mvm_checkout',);
          },
        },),
        it({
          name: 'the question to the machine sends the raw command for a recorded machine',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            /**
             Beam stand-in state.
             */
            const state = await prepareBeamWorld({
              machines: { [FULL_NAME]: beamMachine(), },
              sandbox,
              scenario: {
                execReply: {
                  exit_code: 0,
                  stderr: '',
                  stdout: '',
                },
              },
            },);
            /**
             Provider-record folder holding a root account.
             */
            const records = await writeProviderRecord(
              sandbox,
              { commandUser: 'root', provider: 'beam', },
            );
            using _environment = withEnvironment({
              ...beamEnv({ state, }),
              [RECORDS_ENV]: records,
            },);
            /**
             Answer of the short question.
             */
            const answer = await askBeamMachine({
              deadlineMs: 15_000,
              name: NAME,
              words: ['test -e /root/.claim',],
            },);
            expect(answer.kind,).toBe('answered',);
            /**
             Calls the Beam stand-in recorded.
             */
            const calls = await beamCalls({ state, });
            expect(calls,).toHaveLength(1,);
            /**
             The call as one line.
             */
            const sent = (calls[0] ?? []).join(' ',);
            expect(sent,).toContain('test -e /root/.claim',);
            expect(sent,).not.toContain('mvm_checkout',);
          },
        },),
      ],
    },),
  ],
},);
