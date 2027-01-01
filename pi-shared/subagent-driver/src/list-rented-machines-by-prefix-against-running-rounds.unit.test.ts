/**
 The five controls of the command that counts the machines standing by their two-letter prefix against the rounds running:
 a stand-in listing program, a stand-in service manager and a runs folder of the test's own, so no case reads a real
 backend or this machine's units.

 Each stand-in here is written by hand, and no claim about real behaviour rests on one. The shape of a machine row is the
 one `package/mvm/cli/src/cli.ts` prints (`${name.padEnd(24)} ${state}  (${vcpus} vCPUs, ${memoryGiB} GiB)`), and the shape
 of a block of unit properties is the one `package/pi-shared/subagent-driver/src/running-pi-units.ts` reads, which is
 `systemctl --user show --property=Id,ActiveState,ActiveEnterTimestampMonotonic,MainPID pi-*.service`.

 @module
 */

import { execFile, } from 'node:child_process';
import {
  chmod,
  mkdir,
  mkdtemp,
  rm,
  writeFile,
} from 'node:fs/promises';
import {
  delimiter,
  dirname,
  join,
} from 'node:path';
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
 The command file this test runs as a program, relative to this test's own folder.
 */
const COMMAND_FILE = 'list-rented-machines-by-prefix-against-running-rounds.ts';

/**
 The column the listing's own program pads a machine's name to, which is `NAME_COL_WIDTH` in
 `package/mvm/cli/src/cli.ts`.
 */
const NAME_COLUMN_WIDTH = 24;

/**
 The state a machine row of a stand-in listing carries.
 */
const STAND_IN_STATE = 'running';

/**
 The processor count a stand-in row's size clause carries. It stands for no machine's size: the clause's shape is the
 listing program's, and the numbers in it are this fixture's own.
 */
const STAND_IN_VCPUS = 4;

/**
 The memory a stand-in row's size clause carries, made up for the same reason.
 */
const STAND_IN_MEMORY_GIB = 12;

/**
 The prefix one stand-in machine of this file is named with. No machine of a round carries it: a round's label is
 `<prefix>-r<n>`, and no line of this file writes that shape, so a scan of the branch reads no live machine's name here.
 */
const STAND_IN_PREFIX = 'zz';

/**
 The prefix the other stand-in machine of this file is named with, and the one a prompt of the fixture names.
 */
const OTHER_STAND_IN_PREFIX = 'vv';

/**
 The project path a stand-in program of this file prints on its error stream, built the way
 `package/mvm/cli/src/backend/ovh/fixture.ovh-api-stand-in.ts` builds one (`cloudPath`) from its own made-up project
 identifier (`STAND_IN_PROJECT`, `mvm-stand-in-project` there).
 */
const STAND_IN_PROJECT_PATH = '/v1/cloud/project/mvm-stand-in-project/instance';

/**
 The made-up project identifier the stand-in path above carries, which no line of this command may print.
 */
const STAND_IN_PROJECT_IDENTIFIER = 'mvm-stand-in-project';

/**
 The first words of every stand-in program this file writes that prints a line, as the shell's own `printf` reads them, so no
 stand-in spells the escape of a line ending itself.
 */
const PRINTF_ONE_LINE = String.raw`printf '%s\n' `;

/**
 One machine row, as the listing program prints it.

 @param name - the instance's name, which the provider carries with the program's own `mvm-` in front of it

 @returns the row

 @example
 ```ts
 const row = aRowOf({ name: 'mvm-zz-alpha' });
 ```
 */
function aRowOf({ name, }: { readonly name: string },): string {
  return `${name
    .padEnd(
    NAME_COLUMN_WIDTH,
    )} ${STAND_IN_STATE}  (${String(STAND_IN_VCPUS,)} vCPUs, ${String(STAND_IN_MEMORY_GIB,)} GiB)`;
}

/**
 The body of a stand-in listing program that prints rows and ends zero.

 @param rows - the rows it prints

 @returns the script's body

 @example
 ```ts
 await writeProgram({ folder: bins, name: 'mvm', body: printsRowsOf({ rows: [aRowOf({ name: 'mvm-zz-alpha' })], }) });
 ```
 */
function printsRowsOf({ rows, }: { readonly rows: readonly string[] },): string {
  return `${PRINTF_ONE_LINE}${rows
    .map(function quoted(row,) {
      return `'${row}'`;
    },)
    .join(' ',)}`;
}

/**
 The body of a stand-in listing program that prints one line on its error stream and ends `1`, as the real program does
 when every read of the listing failed (`package/mvm/cli/README.md`, the section on a read that fails while a command
 resolves its machine).

 @param line - the line it prints

 @returns the script's body

 @example
 ```ts
 await writeProgram({ folder: bins, name: 'mvm', body: failsWith({ line: 'mvm: no answer' }) });
 ```
 */
function failsWith({ line, }: { readonly line: string },): string {
  return `${PRINTF_ONE_LINE}'${line}' >&2\nexit 1`;
}

/**
 The body of a stand-in service manager that answers the list of running units with one block, which is the shape a run
 whose unit is active reads as one round running.

 @param runName - the name of the round whose unit is active

 @returns the script's body

 @example
 ```ts
 await writeProgram({ folder: bins, name: 'systemctl', body: showsOneRound({ runName: 'zz-round' }) });
 ```
 */
function showsOneRound({ runName, }: { readonly runName: string },): string {
  return `${PRINTF_ONE_LINE}'ActiveEnterTimestampMonotonic=1000' 'ActiveState=active' 'Id=pi-${runName}.service' 'MainPID=4242' ''`;
}

/**
 The body of a stand-in service manager that ends `1` with the line a manager that is not there prints, so no round is
 counted and nothing about a round is guessed.

 @returns the script's body

 @example
 ```ts
 await writeProgram({ folder: bins, name: 'systemctl', body: answersNoBus() });
 ```
 */
function answersNoBus(): string {
  return `${PRINTF_ONE_LINE}'Failed to connect to bus: No such file or directory' >&2\nexit 1`;
}

/**
 A folder a test throws away.

 @returns the folder, and how to remove it

 @example
 ```ts
 await using folder = await makeFolder();
 ```
 */
async function makeFolder(): Promise<{
  readonly path: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>
}> {
  /**
   The folder.
   */
  const path = await mkdtemp(join(scratchRoot(), 'pi-standing-machines-',),);
  return {
    path,
    async [Symbol.asyncDispose]() {
      await rm(path, { recursive: true, force: true, },);
    },
  };
}

/**
 Makes a folder with a program folder of its own.

 @returns the folder and where its programs live

 @example
 ```ts
 await using folder = await makeFolderWithPrograms();
 ```
 */
async function makeFolderWithPrograms(): Promise<{
  readonly path: string;
  readonly bins: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>
}> {
  /**
   The folder a test throws away.
   */
  const folder = await makeFolder();
  /**
   Where the stand-in programs live.
   */
  const bins = join(folder.path, 'bin',);
  await mkdir(bins,);
  return {
    path: folder.path,
    bins,
    [Symbol.asyncDispose]: folder[Symbol.asyncDispose],
  };
}

/**
 Writes one stand-in program.

 @param folder - the folder the programs live in

 @param name - the program's name

 @param body - what it does, as a bash body

 @example
 ```ts
 await writeProgram({ folder: bins, name: 'systemctl', body: 'exit 0' });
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
}): Promise<string> {
  /**
   The program's file.
   */
  const file = join(folder, name,);
  await writeFile(file, `#!/usr/bin/env bash\n${body}\n`,);
  await chmod(file, 0o700,);
  return file;
}

/**
 Runs the command as a program, with the test's own programs ahead of node.

 @param request - the command's words, the folder whose programs it uses, and where its rounds' prompts live

 @returns the status and both streams

 @example
 ```ts
 const ran = await runTheCommand({ words: [], folder, runsFolder: '/runs' });
 ```
 */
async function runTheCommand({
  words,
  folder,
  runsFolder,
}: {
  readonly words: readonly string[];
  readonly folder: {
    readonly path: string;
    readonly bins: string;
  };
  readonly runsFolder: string;
}): Promise<{
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
}> {
  /**
   The programs the command may run, then the node that runs it.
   */
  const path = [
    folder.bins,
    dirname(process.execPath,),
    '/usr/bin',
  ].join(delimiter,);
  try {
    /**
     What the command printed.
     */
    const done = await execFileAsync(process.execPath, [
      new URL(COMMAND_FILE, import.meta.url,).pathname,
      ...words,
      `--runs-folder=${runsFolder}`,
    ], {
      env: {
        PATH: path,
        HOME: folder.path,
      },
      encoding: 'utf8',
      timeout: 60_000,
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

await describe({
  name: '',
  children: [
    it({
      name: 'prints no count of machines when the listing ended nonzero, and a line that says the listing failed',
      fn: async () => {
        await using folder = await makeFolderWithPrograms();
        /**
         The listing program, which ends nonzero with one line as the real one does after its last read failed.
         */
        const mvm = await writeProgram({
          folder: folder.bins,
          name: 'mvm',
          body: failsWith({ line: `mvm: OVHcloud GET ${STAND_IN_PROJECT_PATH} answered 500: Internal server error`, },),
        },);
        /**
         A manager that answers with no running round, so nothing but the listing is judged here.
         */
        await writeProgram({
          folder: folder.bins,
          name: 'systemctl',
          body: `${PRINTF_ONE_LINE}''`,
        },);
        /**
         What the command printed.
         */
        const ran = await runTheCommand({
          words: [`--mvm=${mvm}`, '--backend=ovh',],
          folder,
          runsFolder: folder.path,
        },);
        expect(ran.status,).not.toBe(0,);
        // The whole of what it printed is the one line that says the listing failed: no count of machines, no `0`, and the
        // program's own words beside it.
        expect(ran.stdout,).toBe(`LISTING FAILED, NO COUNT | listing exit 1 | mvm: OVHcloud GET /v1/cloud/project/<project>/instance answered 500: Internal server error\n`,);
      },
    },),
    it({
      name: 'counts the machines of a listing by their two-letter prefix and names no machine',
      fn: async () => {
        await using folder = await makeFolderWithPrograms();
        /**
         The rows three machines of two prefixes stand for.
         */
        const rows = [
          aRowOf({ name: `mvm-${STAND_IN_PREFIX}-alpha`, },),
          aRowOf({ name: `mvm-${STAND_IN_PREFIX}-beta`, },),
          aRowOf({ name: `mvm-${OTHER_STAND_IN_PREFIX}-gamma`, },),
        ];
        /**
         The listing program.
         */
        const mvm = await writeProgram({
          folder: folder.bins,
          name: 'mvm',
          body: printsRowsOf({ rows, },),
        },);
        await writeProgram({
          folder: folder.bins,
          name: 'systemctl',
          body: `${PRINTF_ONE_LINE}''`,
        },);
        /**
         What the command printed.
         */
        const ran = await runTheCommand({
          words: [`--mvm=${mvm}`, '--backend=ovh',],
          folder,
          runsFolder: folder.path,
        },);
        expect(ran.status,).toBe(0,);
        expect(ran.stdout,).toContain('machines standing: 3',);
        expect(ran.stdout,).toContain(`${STAND_IN_PREFIX}:2`,);
        expect(ran.stdout,).toContain(`${OTHER_STAND_IN_PREFIX}:1`,);
        expect(ran.stdout,).toContain('lines of another shape: 0',);
        expect(ran.stdout,).not.toContain(`${STAND_IN_PREFIX}-alpha`,);
        expect(ran.stdout,).not.toContain(`${OTHER_STAND_IN_PREFIX}-gamma`,);
      },
    },),
    it({
      name: 'names a prefix that stands and no running round claims, with the round its prompt names',
      fn: async () => {
        await using folder = await makeFolderWithPrograms();
        /**
         The listing program, whose one row names a machine of a prefix no running round claims.
         */
        const mvm = await writeProgram({
          folder: folder.bins,
          name: 'mvm',
          body: printsRowsOf({ rows: [aRowOf({ name: `mvm-${STAND_IN_PREFIX}-alpha`, },),], },),
        },);
        /**
         The round that is running, whose prompt names the other prefix, so that prefix is claimed.
         */
        const runningRound = `${OTHER_STAND_IN_PREFIX}-round`;
        await writeProgram({
          folder: folder.bins,
          name: 'systemctl',
          body: showsOneRound({ runName: runningRound, },),
        },);
        /**
         The round whose prompt names the prefix that stands, and which is not running.
         */
        const endedRound = 'an-ended-round';
        /**
         The folder both prompts lie in.
         */
        const runsFolder = join(folder.path, 'runs',);
        await mkdir(runsFolder,);
        await writeFile(
          join(runsFolder, `${endedRound}-prompt.md`,),
          `Give your machine a name that begins \`${STAND_IN_PREFIX}-\` and that no machine of yours has had before.\n`,
        );
        await writeFile(
          join(runsFolder, `${runningRound}-prompt.md`,),
          `Give your machine a name that begins \`${OTHER_STAND_IN_PREFIX}-\`.\n`,
        );
        /**
         What the command printed.
         */
        const ran = await runTheCommand({
          words: [`--mvm=${mvm}`, '--backend=ovh',],
          folder,
          runsFolder,
        },);
        expect(ran.status,).toBe(0,);
        expect(ran.stdout,).toContain('rounds running: 1',);
        expect(ran.stdout,).toContain(`prefixes of running rounds: ${OTHER_STAND_IN_PREFIX}`,);
        expect(ran.stdout,).toContain(`machines whose prefix no running round names: ${STAND_IN_PREFIX}`,);
        expect(ran.stdout,).toContain(`${STAND_IN_PREFIX} belongs to: ${endedRound}`,);
        // The prefix that stands is named, and no machine of it is.
        expect(ran.stdout,).not.toContain(`${STAND_IN_PREFIX}-alpha`,);
        expect(ran.stdout,).not.toContain(`${OTHER_STAND_IN_PREFIX}-gamma`,);
      },
    },),
    it({
      name: 'masks a project\'s identifier in the line of a failed listing',
      fn: async () => {
        await using folder = await makeFolderWithPrograms();
        /**
         The listing program, which prints the project's path with the identifier it was given.
         */
        const mvm = await writeProgram({
          folder: folder.bins,
          name: 'mvm',
          body: failsWith({ line: `mvm: OVHcloud GET ${STAND_IN_PROJECT_PATH} answered 500: Internal server error`, },),
        },);
        await writeProgram({
          folder: folder.bins,
          name: 'systemctl',
          body: `${PRINTF_ONE_LINE}''`,
        },);
        /**
         What the command printed.
         */
        const ran = await runTheCommand({
          words: [`--mvm=${mvm}`, '--backend=ovh',],
          folder,
          runsFolder: folder.path,
        },);
        expect(ran.stdout,).toContain('/project/<project>',);
        expect(ran.stdout,).not.toContain(STAND_IN_PROJECT_IDENTIFIER,);
      },
    },),
    it({
      name: 'counts no round as running when the service manager does not answer, and says so',
      fn: async () => {
        await using folder = await makeFolderWithPrograms();
        /**
         The listing program, which answers as a listing that read fine.
         */
        const mvm = await writeProgram({
          folder: folder.bins,
          name: 'mvm',
          body: printsRowsOf({ rows: [aRowOf({ name: `mvm-${STAND_IN_PREFIX}-alpha`, },),], },),
        },);
        /**
         The manager, which is not there.
         */
        await writeProgram({
          folder: folder.bins,
          name: 'systemctl',
          body: answersNoBus(),
        },);
        /**
         What the command printed.
         */
        const ran = await runTheCommand({
          words: [`--mvm=${mvm}`, '--backend=ovh',],
          folder,
          runsFolder: folder.path,
        },);
        expect(ran.status,).not.toBe(0,);
        expect(ran.stdout,).toContain('ROUNDS FAILED, NO COUNT',);
        expect(ran.stdout,).not.toContain('rounds running:',);
        expect(ran.stdout,).not.toContain('belongs to:',);
      },
    },),
    it({
      name: 'counts no prefix as claimed or unclaimed when a prompt cannot be read, and says so',
      fn: async () => {
        await using folder = await makeFolderWithPrograms();
        /**
         The listing program, whose one row names a machine of a round's prefix.
         */
        const mvm = await writeProgram({
          folder: folder.bins,
          name: 'mvm',
          body: printsRowsOf({ rows: [aRowOf({ name: `mvm-${STAND_IN_PREFIX}-alpha`, },),], },),
        },);
        await writeProgram({
          folder: folder.bins,
          name: 'systemctl',
          body: `${PRINTF_ONE_LINE}''`,
        },);
        /**
         The round whose prompt is a folder rather than a file, which reading refuses instead of reading it as silence.
         */
        const round = `${STAND_IN_PREFIX}-round`;
        /**
         The folder its prompt lies in, holding a folder named as its prompt.
         */
        const runsFolder = join(folder.path, 'runs',);
        await mkdir(join(runsFolder, `${round}-prompt.md`,), { recursive: true, },);
        /**
         What the command printed.
         */
        const ran = await runTheCommand({
          words: [`--mvm=${mvm}`, '--backend=ovh',],
          folder,
          runsFolder,
        },);
        expect(ran.status,).not.toBe(0,);
        expect(ran.stdout,).toContain('PROMPTS FAILED, NO COUNT',);
        expect(ran.stdout,).not.toContain('belongs to:',);
        expect(ran.stdout,).not.toContain('no prompt names it',);
      },
    },),
  ],
},);
