/**
 The states of the command that counts the refs and the files of every remote ref holding a machine's name as a whole word: a
 listing that names a machine, a listing that names none, a listing whose read failed, and a name a letter or a digit beside makes
 another word.

 The fixture is a repository of the case's own: two commits, one on each of two remote branches, with one file that holds the
 made-up machine's name and one that holds only names a whole word refuses. The listing is a stand-in program on a `PATH` of the
 test's own, written here by hand, so no case asks a provider anything and no claim about real behaviour rests on a stand-in.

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
const COMMAND_FILE = 'count-standing-machines-names-across-every-remote-ref.ts';

/**
 The column the listing's own program pads a machine's name to, which is `NAME_COL_WIDTH` in `package/mvm/cli/src/cli.ts`.
 */
const NAME_COLUMN_WIDTH = 24;

/**
 The state a machine row of a stand-in listing carries.
 */
const STAND_IN_STATE = 'running';

/**
 The processor count a stand-in row's size clause carries. It stands for no machine's size: the clause's shape is the listing
 program's, and the numbers in it are this fixture's own.
 */
const STAND_IN_VCPUS = 4;

/**
 The memory a stand-in row's size clause carries, made up for the same reason.
 */
const STAND_IN_MEMORY_GIB = 12;

/**
 The made-up machine name every case of this file counts: a stand-in for a row of a listing, and no machine's name.

 Its two letters are the prefix this fixture's listing names, and `ab-r1` stands where a round writes its own name, so the
 two-part shape a round's machine carries (`<prefix>-r1`) is written nowhere in this file. A count of it is a count of a name
 nothing alive answers to.
 */
const MADE_UP_NAME = 'zz-ab-r1';

/**
 The file of the first remote branch that holds the made-up name, twice: once bare and once behind the program's own `mvm-` prefix,
 which are the two forms a committed log writes the same machine's name in.
 */
const THE_FILE_HOLDING_THE_NAME = 'the-rounds-own-log.txt';

/**
 The file of the second remote branch, which holds only names that stand beside a letter or a digit and are no whole word of the
 made-up name.
 */
const THE_FILE_HOLDING_NO_WHOLE_WORD = 'a-nearer-spelling.log';

/**
 The names that file holds, each one a spelling a whole-word count refuses: a letter in front of the name, a digit after it, the
 name with the dash after its two letters dropped, and the round's own part with another number.
 */
const NAMES_THAT_ARE_NO_WHOLE_WORD: readonly string[] = [
  `x${MADE_UP_NAME}`,
  `${MADE_UP_NAME}2`,
  'zzab-r1',
  'ab-r12',
];

/**
 The object id a stand-in `git for-each-ref` answers for its one ref: made up, because the two cases that read it answer no repository
 of their own, and forty hexadecimal digits only so its row holds the shape the count reads.
 */
const A_STAND_IN_OBJECT_ID = '0123456789abcdef0123456789abcdef01234567';

/**
 The object id a stand-in `git grep` names in a row no read of this count asked for: made up for the same reason as
 `A_STAND_IN_OBJECT_ID`, and another one, so the row stands under an object the count never passed.
 */
const AN_OBJECT_ID_NOBODY_PASSED = 'fedcba9876543210fedcba9876543210fedcba98';

/**
 The first remote branch's name, which is the one whose file holds the made-up name.
 */
const THE_BRANCH_HOLDING_THE_NAME = 'the-round-s-branch';

/**
 The second remote branch's name, whose file holds none of the made-up name as a whole word.
 */
const THE_OTHER_BRANCH = 'a-branch-carrying-nearer-spellings';

/**
 A third ref of the remote, standing at the commit of `THE_BRANCH_HOLDING_THE_NAME`: two refs of one remote may point at one
 commit, which is what this file's shared-object case counts.
 */
const THE_SECOND_BRANCH_ON_THE_NAME_COMMIT = 'a-second-branch-at-the-same-commit';

/**
 What a fixture's git is asked for, as the words it is given and the folder it runs in.
 */
type GitWords = readonly string[];

/**
 The first words of every stand-in program this file writes that prints a line, as the shell's own `printf` reads them, so no
 stand-in spells the escape of a line ending itself.
 */
const PRINTF_ONE_LINE = String.raw`printf '%s\n' `;

/**
 One machine row, as the listing program prints it.

 @param name - the machine's name, which the listing prints without the program's own prefix

 @returns the row

 @example
 ```ts
 const row = aRowOf({ name: 'zz-ab-r1' });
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
 await writeProgram({ folder: bins, name: 'mvm', body: printsRowsOf({ rows: [aRowOf({ name: 'zz-ab-r1' })] }) });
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
 The body of a stand-in listing program that prints one line on its error stream and ends `1`, as the real program does when every
 read of the listing failed (`package/mvm/cli/README.md`, the section on a read that fails while a command resolves its machine).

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
 Runs one git command in a fixture against plain git, and answers what it printed.

 @param folder - the fixture's folder, which git is asked from

 @param words - the words git is given

 @returns what git printed, and the status it ended with

 @example
 ```ts
 await gitIn({ folder: checkout, words: ['init', '--quiet', '.'] });
 ```
 */
async function gitIn({
  folder,
  words,
}: {
  readonly folder: string;
  readonly words: GitWords;
},): Promise<{
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
}> {
  try {
    /**
     What git printed.
     */
    const done = await execFileAsync('git', [...words,], {
      cwd: folder,
      // Plain git, so no guard of this repository is asked about a repository this test made: nothing here is a command a person
      // runs against the checkout, and the fixture's refs are its own.
      env: {
        PATH: '/usr/bin',
        HOME: folder,
        DBUS_SESSION_BUS_ADDRESS: '',
        GIT_CONFIG_NOSYSTEM: '1',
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

/**
 Runs one git command the fixture cannot go on without, and stops the case with what git said when it fails.

 @param folder - the fixture's folder

 @param words - the words git is given

 @returns what git printed

 @example
 ```ts
 const commit = await theOnlyAnswerOf({ folder: checkout, words: ['rev-parse', 'HEAD'] });
 ```
 */
async function theOnlyAnswerOf({
  folder,
  words,
}: {
  readonly folder: string;
  readonly words: GitWords;
},): Promise<string> {
  /**
   What git printed.
   */
  const done = await gitIn({
    folder,
    words,
  },);
  if (done.status !== 0) {
    throw new Error(`the fixture's own repository could not be made: git ${words.join(' ',)} answered ${
      String(done.status,)
    }: ${done.stderr}`,);
  }
  return done.stdout.trim();
}

/**
 Makes a fixture folder with a program folder of its own.

 @returns the folder and where its stand-in programs live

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
   The folder.
   */
  const path = await mkdtemp(join(scratchRoot(), 'pi-a-name-across-every-ref-',),);
  /**
   Where the stand-in programs live.
   */
  const bins = join(path, 'bin',);
  await mkdir(bins,);
  return {
    path,
    bins,
    async [Symbol.asyncDispose]() {
      await rm(path, { recursive: true, force: true, },);
    },
  };
}

/**
 Writes one stand-in program.

 @param folder - the folder the programs live in

 @param name - the program's name

 @param body - what it does, as a bash body

 @returns the program's file

 @example
 ```ts
 await writeProgram({ folder: bins, name: 'mvm', body: 'exit 0' });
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
},): Promise<string> {
  /**
   The program's file.
   */
  const file = join(folder, name,);
  await writeFile(file, `#!/usr/bin/env bash\n${body}\n`,);
  await chmod(file, 0o700,);
  return file;
}

/**
 Makes the fixture repository every case counts over: two commits, one on each of two remote branches, whose first holds the
 made-up machine's name and whose second holds only the spellings a whole word refuses.

 @param folder - the case's own folder, where the repository is made

 @param withRemoteRefs - whether its two refs under `refs/remotes` are written, which a checkout that was never fetched has none
 of

 @returns the repository's folder

 @example
 ```ts
 const checkout = await makeFixtureRepository({ folder: folder.path });
 ```
 */
async function makeFixtureRepository({
  folder,
  withRemoteRefs = true,
}: {
  readonly folder: string;
  readonly withRemoteRefs?: boolean;
},): Promise<string> {
  /**
   The repository's folder.
   */
  const checkout = join(folder, 'a-checkout',);
  await mkdir(checkout,);
  /**
   A commit's own identity, which the fixture gives itself so no case reads the account's.
   */
  const identity: GitWords = [
    '-c',
    'user.name=a fixture',
    '-c',
    'user.email=fixture@example.invalid',
  ];
  await theOnlyAnswerOf({
    folder: checkout,
    words: ['init', '--quiet', '.',],
  },);
  await writeFile(join(checkout, THE_FILE_HOLDING_THE_NAME,), [
    `# the round's own log`,
    `${MADE_UP_NAME} was made and destroyed`,
    `mvm-${MADE_UP_NAME} is how the provider spells it`,
    '',
  ].join('\n',),);
  await theOnlyAnswerOf({
    folder: checkout,
    words: ['add', '--', THE_FILE_HOLDING_THE_NAME,],
  },);
  await theOnlyAnswerOf({
    folder: checkout,
    words: [
      ...identity,
      'commit',
      '--quiet',
      '--no-gpg-sign',
      '--no-verify',
      '--message=the round holds its own name',
      '--',
      THE_FILE_HOLDING_THE_NAME,
    ],
  },);
  /**
   The commit of the branch whose file holds the made-up name.
   */
  const holding = await theOnlyAnswerOf({
    folder: checkout,
    words: ['rev-parse', 'HEAD',],
  },);
  await theOnlyAnswerOf({
    folder: checkout,
    words: ['rm', '--quiet', '--', THE_FILE_HOLDING_THE_NAME,],
  },);
  await writeFile(join(checkout, THE_FILE_HOLDING_NO_WHOLE_WORD,), `${NAMES_THAT_ARE_NO_WHOLE_WORD.join('\n',)}\n`,);
  await theOnlyAnswerOf({
    folder: checkout,
    words: ['add', '--', THE_FILE_HOLDING_NO_WHOLE_WORD,],
  },);
  await theOnlyAnswerOf({
    folder: checkout,
    words: [
      ...identity,
      'commit',
      '--quiet',
      '--no-gpg-sign',
      '--no-verify',
      '--message=a branch carries nearer spellings',
      '--',
      THE_FILE_HOLDING_THE_NAME,
      THE_FILE_HOLDING_NO_WHOLE_WORD,
    ],
  },);
  /**
   The commit of the branch whose file holds none of the name as a whole word.
   */
  const nearer = await theOnlyAnswerOf({
    folder: checkout,
    words: ['rev-parse', 'HEAD',],
  },);
  // The two branches are the remote's, which is what the count reads: the repository is made without a remote, and its
  // remote-tracking refs are written straight.
  if (withRemoteRefs) {
    await theOnlyAnswerOf({
      folder: checkout,
      words: ['update-ref', `refs/remotes/origin/${THE_BRANCH_HOLDING_THE_NAME}`, holding,],
    },);
    await theOnlyAnswerOf({
      folder: checkout,
      words: ['update-ref', `refs/remotes/origin/${THE_OTHER_BRANCH}`, nearer,],
    },);
  }
  return checkout;
}

/**
 Runs the command as a program, with the test's own programs ahead of node.

 @param request - the command's words and the folder whose programs it uses

 @returns the status and both streams

 @example
 ```ts
 const ran = await runTheCommand({ words: [], folder });
 ```
 */
async function runTheCommand({
  words,
  folder,
}: {
  readonly words: readonly string[];
  readonly folder: {
    readonly path: string;
    readonly bins: string;
  };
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
    ], {
      cwd: folder.path,
      env: {
        PATH: path,
        HOME: folder.path,
        DBUS_SESSION_BUS_ADDRESS: '',
      },
      encoding: 'utf8',
      timeout: 300_000,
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
      name: 'counts the one ref and the one file that hold the name a listing names, and prints no name',
      fn: async () => {
        await using folder = await makeFolderWithPrograms();
        /**
         The fixture repository the count reads.
         */
        const checkout = await makeFixtureRepository({ folder: folder.path, },);
        /**
         The listing program, whose one row names the made-up machine.
         */
        const mvm = await writeProgram({
          folder: folder.bins,
          name: 'mvm',
          body: printsRowsOf({ rows: [aRowOf({ name: MADE_UP_NAME, },),], },),
        },);
        /**
         What the command printed.
         */
        const ran = await runTheCommand({
          words: [`--mvm=${mvm}`, '--backend=ovh', `--checkout-folder=${checkout}`,],
          folder,
        },);
        expect(ran.status,).toBe(0,);
        expect(ran.stdout,).toContain('machines standing: 1',);
        expect(ran.stdout,).toContain('remote refs read: 2',);
        // One branch holds the name, in one file, and the name behind the program's own prefix is that same file's other line.
        expect(ran.stdout,).toContain('prefix zz: refs holding its name: 1 | files holding it: 1',);
        // A line carries a prefix and a count, and never the name it counted or a ref it was found in.
        expect(ran.stdout,).not.toContain(MADE_UP_NAME,);
        expect(ran.stdout,).not.toContain('refs/remotes/',);
      },
    },),
    it({
      name: 'counts no ref and no file when the listing names no machine',
      fn: async () => {
        await using folder = await makeFolderWithPrograms();
        /**
         The fixture repository, which no machine's name is counted in here.
         */
        const checkout = await makeFixtureRepository({ folder: folder.path, },);
        /**
         The listing program, which prints nothing and ends zero.
         */
        const mvm = await writeProgram({
          folder: folder.bins,
          name: 'mvm',
          body: `${PRINTF_ONE_LINE}''`,
        },);
        /**
         What the command printed.
         */
        const ran = await runTheCommand({
          words: [`--mvm=${mvm}`, '--backend=ovh', `--checkout-folder=${checkout}`,],
          folder,
        },);
        expect(ran.status,).toBe(0,);
        expect(ran.stdout,).toContain('machines standing: 0',);
        expect(ran.stdout,).toContain('remote refs read: 2',);
        // A listing that names no machine asks for no count of one, so no machine's line stands and the moment is still said.
        expect(ran.stdout,).not.toContain('refs holding its name',);
        expect(ran.stdout,).not.toContain(MADE_UP_NAME,);
      },
    },),
    it({
      name: 'stops with a line and prints no count when the listing\'s read failed',
      fn: async () => {
        await using folder = await makeFolderWithPrograms();
        /**
         The listing program, which ends nonzero with one line as the real one does after its last read failed.
         */
        const mvm = await writeProgram({
          folder: folder.bins,
          name: 'mvm',
          body: failsWith({ line: 'mvm: OVHcloud GET /v1/cloud/project/mvm-stand-in-project/instance answered 500: Internal server error', },),
        },);
        /**
         What the command printed.
         */
        const ran = await runTheCommand({
          words: [`--mvm=${mvm}`, '--backend=ovh', `--checkout-folder=${folder.path}`,],
          folder,
        },);
        expect(ran.status,).not.toBe(0,);
        // The whole of what it printed is the one line that says the listing failed: no count of machines, no `0`, no ref and the
        // program's own words beside it with the project's identifier masked.
        expect(ran.stdout,).toBe('LISTING FAILED, NO COUNT | listing exit 1 | mvm: OVHcloud GET /v1/cloud/project/<project>/instance answered 500: Internal server error\n',);
      },
    },),
    it({
      name: 'counts no spelling a letter or a digit beside the name makes another word',
      fn: async () => {
        await using folder = await makeFolderWithPrograms();
        /**
         The fixture repository whose second branch holds the nearer spellings.
         */
        const checkout = await makeFixtureRepository({ folder: folder.path, },);
        // The positive control: a read that is no whole-word read does find the nearer spellings in the second branch, so the
        // count of 1 ref below is a refusal of them and not an empty fixture.
        expect(
          await theOnlyAnswerOf({
            folder: checkout,
            words: [
              'grep',
              '--name-only',
              '--fixed-strings',
              // git grep writes the option that names a pattern as -e and has no longer form of it.
              '-e',
              MADE_UP_NAME,
              `refs/remotes/origin/${THE_OTHER_BRANCH}`,
            ],
          },),
        ).toBe(`refs/remotes/origin/${THE_OTHER_BRANCH}:${THE_FILE_HOLDING_NO_WHOLE_WORD}`,);
        /**
         The listing program, whose one row names the made-up machine.
         */
        const mvm = await writeProgram({
          folder: folder.bins,
          name: 'mvm',
          body: printsRowsOf({ rows: [aRowOf({ name: MADE_UP_NAME, },),], },),
        },);
        /**
         What the command printed.
         */
        const ran = await runTheCommand({
          words: [`--mvm=${mvm}`, '--backend=ovh', `--checkout-folder=${checkout}`,],
          folder,
        },);
        expect(ran.status,).toBe(0,);
        expect(ran.stdout,).toContain('remote refs read: 2',);
        expect(ran.stdout,).toContain('prefix zz: refs holding its name: 1 | files holding it: 1',);
      },
    },),
    it({
      name: 'stops with a line when the read of the remote refs failed, and prints no count',
      fn: async () => {
        await using folder = await makeFolderWithPrograms();
        /**
         The listing program, whose one row names the made-up machine.
         */
        const mvm = await writeProgram({
          folder: folder.bins,
          name: 'mvm',
          body: printsRowsOf({ rows: [aRowOf({ name: MADE_UP_NAME, },),], },),
        },);
        /**
         What the command printed, asked of a folder that is no repository at all.
         */
        const ran = await runTheCommand({
          words: [`--mvm=${mvm}`, '--backend=ovh', `--checkout-folder=${folder.path}`,],
          folder,
        },);
        expect(ran.status,).not.toBe(0,);
        expect(ran.stdout,).toContain('REFS FAILED, NO COUNT',);
        expect(ran.stdout,).not.toContain('refs holding its name',);
        expect(ran.stdout,).not.toContain('remote refs read:');
      },
    },),
    it({
      name: 'counts no ref and no file when the name a listing names stands nowhere',
      fn: async () => {
        await using folder = await makeFolderWithPrograms();
        /**
         The fixture repository, whose two branches hold no machine of this name.
         */
        const checkout = await makeFixtureRepository({ folder: folder.path, },);
        /**
         The listing program, whose one row names a machine of another round: a name this remote never saw.
         */
        const mvm = await writeProgram({
          folder: folder.bins,
          name: 'mvm',
          body: printsRowsOf({ rows: [aRowOf({ name: 'vv-another-round', },),], },),
        },);
        /**
         What the command printed.
         */
        const ran = await runTheCommand({
          words: [`--mvm=${mvm}`, '--backend=ovh', `--checkout-folder=${checkout}`,],
          folder,
        },);
        expect(ran.status,).toBe(0,);
        expect(ran.stdout,).toContain('remote refs read: 2',);
        expect(ran.stdout,).toContain('prefix vv: refs holding its name: 0 | files holding it: 0',);
      },
    },),
    it({
      name: 'stops with a line and counts nothing when the checkout\'s remote holds no ref',
      fn: async () => {
        await using folder = await makeFolderWithPrograms();
        /**
         The fixture repository, taken as a checkout that was never fetched, so nothing stands under `refs/remotes`.
         */
        const checkout = await makeFixtureRepository({
          folder: folder.path,
          withRemoteRefs: false,
        },);
        /**
         The listing program, whose one row names the made-up machine.
         */
        const mvm = await writeProgram({
          folder: folder.bins,
          name: 'mvm',
          body: printsRowsOf({ rows: [aRowOf({ name: MADE_UP_NAME, },),], },),
        },);
        /**
         What the command printed.
         */
        const ran = await runTheCommand({
          words: [`--mvm=${mvm}`, '--backend=ovh', `--checkout-folder=${checkout}`,],
          folder,
        },);
        expect(ran.status,).not.toBe(0,);
        expect(ran.stdout,).toContain('NO REMOTE REFS, NO COUNT',);
        expect(ran.stdout,).toContain('holds no ref under refs/remotes',);
        // A count of nothing over a remote nobody read is no count, so neither the ref line nor a machine's line stands.
        expect(ran.stdout,).not.toContain('remote refs read:',);
        expect(ran.stdout,).not.toContain('refs holding its name',);
      },
    },),
    it({
      name: 'counts nothing when a row of the refs carries no object id',
      fn: async () => {
        await using folder = await makeFolderWithPrograms();
        // A stand-in git, written here by hand: its one row carries the ref's name and the ref it points at but no object id, which
        // is no row the format this count asks for prints, and no ref this count can read.
        await writeProgram({
          folder: folder.bins,
          name: 'git',
          body: [
            `if [ "$1" = "for-each-ref" ]; then ${PRINTF_ONE_LINE}'refs/remotes/origin/one'; exit 0; fi`,
            'exit 0',
          ].join('\n',),
        },);
        /**
         The listing program, whose one row names the made-up machine.
         */
        const mvm = await writeProgram({
          folder: folder.bins,
          name: 'mvm',
          body: printsRowsOf({ rows: [aRowOf({ name: MADE_UP_NAME, },),], },),
        },);
        /**
         What the command printed.
         */
        const ran = await runTheCommand({
          words: [`--mvm=${mvm}`, '--backend=ovh', `--checkout-folder=${folder.path}`,],
          folder,
        },);
        expect(ran.status,).not.toBe(0,);
        expect(ran.stdout,).toContain('NO REMOTE REFS, NO COUNT',);
        expect(ran.stdout,).not.toContain('refs holding its name',);
      },
    },),
    it({
      name: 'stops one machine\'s count with a line naming its prefix when the grep answer is not the rows this count reads',
      fn: async () => {
        await using folder = await makeFolderWithPrograms();
        /**
         A stand-in git, written here by hand: it answers one remote ref, and a grep whose row names no ref at all, which is no
         answer a real git gives and one this count must refuse rather than read as a count.
         */
        await writeProgram({
          folder: folder.bins,
          name: 'git',
          body: [
            `if [ "$1" = "for-each-ref" ]; then printf '%s\\t\\t%s\\n' 'refs/remotes/origin/one' '${A_STAND_IN_OBJECT_ID}'; exit 0; fi`,
            String.raw`printf '%s\0' 'a row that names no ref'`,
          ].join('\n',),
        },);
        /**
         The listing program, whose one row names the made-up machine.
         */
        const mvm = await writeProgram({
          folder: folder.bins,
          name: 'mvm',
          body: printsRowsOf({ rows: [aRowOf({ name: MADE_UP_NAME, },),], },),
        },);
        /**
         What the command printed.
         */
        const ran = await runTheCommand({
          words: [`--mvm=${mvm}`, '--backend=ovh', `--checkout-folder=${folder.path}`,],
          folder,
        },);
        expect(ran.status,).not.toBe(0,);
        expect(ran.stdout,).toContain('COUNT FAILED, NO COUNT | prefix zz |');
        expect(ran.stdout,).toContain('is not the ref:path rows this count reads',);
        expect(ran.stdout,).not.toContain('refs holding its name',);
      },
    },),
    it({
      name: 'stops one machine\'s count with a line when a row stands under an object this count did not pass',
      fn: async () => {
        await using folder = await makeFolderWithPrograms();
        /**
         A stand-in git, written here by hand: it answers one remote ref, and a grep whose row stands under an object id the count
         never passed, which is no answer a real git gives and one this count must refuse rather than count a ref from.
         */
        await writeProgram({
          folder: folder.bins,
          name: 'git',
          body: [
            `if [ "$1" = "for-each-ref" ]; then printf '%s\\t\\t%s\\n' 'refs/remotes/origin/one' '${A_STAND_IN_OBJECT_ID}'; exit 0; fi`,
            String.raw`printf '%s\0' '${AN_OBJECT_ID_NOBODY_PASSED}:a-file.log'`,
          ].join('\n',),
        },);
        /**
         The listing program, whose one row names the made-up machine.
         */
        const mvm = await writeProgram({
          folder: folder.bins,
          name: 'mvm',
          body: printsRowsOf({ rows: [aRowOf({ name: MADE_UP_NAME, },),], },),
        },);
        /**
         What the command printed.
         */
        const ran = await runTheCommand({
          words: [`--mvm=${mvm}`, '--backend=ovh', `--checkout-folder=${folder.path}`,],
          folder,
        },);
        expect(ran.status,).not.toBe(0,);
        expect(ran.stdout,).toContain('COUNT FAILED, NO COUNT | prefix zz |');
        expect(ran.stdout,).toContain('names an object this count did not pass',);
        expect(ran.stdout,).not.toContain(AN_OBJECT_ID_NOBODY_PASSED,);
        expect(ran.stdout,).not.toContain('refs holding its name',);
      },
    },),
    it({
      name: 'stops one machine\'s count with a line and masks every ref a failed grep named',
      fn: async () => {
        await using folder = await makeFolderWithPrograms();
        /**
         The ref the stand-in git says the grep could not read, which no line may carry.
         */
        const aRef = 'refs/remotes/origin/one';
        /**
         A stand-in git, written here by hand: it answers one remote ref, and a grep that ends `2` with a line naming that ref, as
         a read that could not open it would.
         */
        await writeProgram({
          folder: folder.bins,
          name: 'git',
          body: [
            `if [ "$1" = "for-each-ref" ]; then printf '%s\\t\\t%s\\n' '${aRef}' '${A_STAND_IN_OBJECT_ID}'; exit 0; fi`,
            `${PRINTF_ONE_LINE}"fatal: bad object ${aRef}" >&2`,
            'exit 2',
          ].join('\n',),
        },);
        /**
         The listing program, whose one row names the made-up machine.
         */
        const mvm = await writeProgram({
          folder: folder.bins,
          name: 'mvm',
          body: printsRowsOf({ rows: [aRowOf({ name: MADE_UP_NAME, },),], },),
        },);
        /**
         What the command printed.
         */
        const ran = await runTheCommand({
          words: [`--mvm=${mvm}`, '--backend=ovh', `--checkout-folder=${folder.path}`,],
          folder,
        },);
        expect(ran.status,).not.toBe(0,);
        expect(ran.stdout,).toContain('COUNT FAILED, NO COUNT | prefix zz |');
        expect(ran.stdout,).toContain('fatal: bad object <a remote ref>',);
        expect(ran.stdout,).not.toContain(aRef,);
        expect(ran.stdout,).not.toContain('refs holding its name',);
      },
    },),
    it({
      name: 'counts a branch deleted between the listing and the read of the refs',
      fn: async () => {
        await using folder = await makeFolderWithPrograms();
        /**
         The fixture repository, whose branch holding the made-up name is the one this case deletes.
         */
        const checkout = await makeFixtureRepository({ folder: folder.path, },);
        // A stand-in git, written here by hand: the real git answers the read of the refs, the ref holding the made-up name is
        // deleted once that answer is printed, and every other call reaches the real git. So the grep is handed a ref the remote
        // no longer holds, which is what a merge landing in the middle of a count leaves behind.
        await writeProgram({
          folder: folder.bins,
          name: 'git',
          body: [
            'if [ "$1" = "for-each-ref" ]; then',
            '  PATH=/usr/bin git "$@"',
            '  status=$?',
            `  PATH=/usr/bin git update-ref -d 'refs/remotes/origin/${THE_BRANCH_HOLDING_THE_NAME}'`,
            '  exit "$status"',
            'fi',
            'PATH=/usr/bin git "$@"',
          ].join('\n',),
        },);
        /**
         The listing program, whose one row names the made-up machine.
         */
        const mvm = await writeProgram({
          folder: folder.bins,
          name: 'mvm',
          body: printsRowsOf({ rows: [aRowOf({ name: MADE_UP_NAME, },),], },),
        },);
        /**
         What the command printed.
         */
        const ran = await runTheCommand({
          words: [`--mvm=${mvm}`, '--backend=ovh', `--checkout-folder=${checkout}`,],
          folder,
        },);
        // Both refs were listed, so both are read, and the one the merge deleted still answers for its commit.
        expect(ran.stdout,).toContain('remote refs read: 2',);
        expect(ran.stdout,).toContain('prefix zz: refs holding its name: 1 | files holding it: 1',);
        expect(ran.stdout,).not.toContain('COUNT FAILED',);
        expect(ran.status,).toBe(0,);
      },
    },),
    it({
      name: 'counts a name one commit holds under two refs once for each ref, in two files',
      fn: async () => {
        await using folder = await makeFolderWithPrograms();
        /**
         The fixture repository, whose remote gets a third ref at the commit holding the made-up name.
         */
        const checkout = await makeFixtureRepository({ folder: folder.path, },);
        /**
         The commit the branch holding the made-up name stands at.
         */
        const nameCommit = await theOnlyAnswerOf({
          folder: checkout,
          words: ['rev-parse', `refs/remotes/origin/${THE_BRANCH_HOLDING_THE_NAME}`,],
        },);
        // Two refs of the remote now point at that one commit. The two numbers are per ref, so the one file holding the name is
        // counted once for each of them, which a read that counted the object once would undercount.
        await theOnlyAnswerOf({
          folder: checkout,
          words: ['update-ref', `refs/remotes/origin/${THE_SECOND_BRANCH_ON_THE_NAME_COMMIT}`, nameCommit,],
        },);
        /**
         The listing program, whose one row names the made-up machine.
         */
        const mvm = await writeProgram({
          folder: folder.bins,
          name: 'mvm',
          body: printsRowsOf({ rows: [aRowOf({ name: MADE_UP_NAME, },),], },),
        },);
        /**
         What the command printed.
         */
        const ran = await runTheCommand({
          words: [`--mvm=${mvm}`, '--backend=ovh', `--checkout-folder=${checkout}`,],
          folder,
        },);
        expect(ran.status,).toBe(0,);
        expect(ran.stdout,).toContain('remote refs read: 3',);
        expect(ran.stdout,).toContain('prefix zz: refs holding its name: 2 | files holding it: 2',);
      },
    },),
    it({
      name: 'carries no object id when a failed read names the one the count passed',
      fn: async () => {
        await using folder = await makeFolderWithPrograms();
        /**
         The fixture repository, whose one ref is the object the stand-in git says it could not parse.
         */
        const checkout = await makeFixtureRepository({ folder: folder.path, },);
        // A stand-in git, written here by hand: the real git answers the read of the refs, and the grep fails with git's own words
        // for an object it cannot parse, naming the object of one ref of this remote, which is one of the object ids the count
        // passes once it reads the refs by them. No line of the count may carry that object id.
        await writeProgram({
          folder: folder.bins,
          name: 'git',
          body: [
            'if [ "$1" = "for-each-ref" ]; then PATH=/usr/bin git "$@"; exit $?; fi',
            `object=$(PATH=/usr/bin git rev-parse 'refs/remotes/origin/${THE_OTHER_BRANCH}')`,
            `${PRINTF_ONE_LINE}"fatal: unable to parse object: $object" >&2`,
            'exit 128',
          ].join('\n',),
        },);
        /**
         The listing program, whose one row names the made-up machine.
         */
        const mvm = await writeProgram({
          folder: folder.bins,
          name: 'mvm',
          body: printsRowsOf({ rows: [aRowOf({ name: MADE_UP_NAME, },),], },),
        },);
        /**
         What the command printed.
         */
        const ran = await runTheCommand({
          words: [`--mvm=${mvm}`, '--backend=ovh', `--checkout-folder=${checkout}`,],
          folder,
        },);
        /**
         The object id the failed read named.
         */
        const objectId = await theOnlyAnswerOf({
          folder: checkout,
          words: ['rev-parse', `refs/remotes/origin/${THE_OTHER_BRANCH}`,],
        },);
        expect(ran.status,).not.toBe(0,);
        expect(ran.stdout,).toContain('COUNT FAILED, NO COUNT | prefix zz |',);
        expect(ran.stdout,).toContain('fatal: unable to parse object: <a remote object>',);
        expect(ran.stdout,).not.toContain('refs holding its name',);
        // A count's record holds no ref and no object id, so the line the program's words reach carries neither.
        expect(ran.stdout,).not.toContain(objectId,);
      },
    },),
    it({
      name: 'says why the program the caller named could not be started, and prints no count',
      fn: async () => {
        await using folder = await makeFolderWithPrograms();
        /**
         A listing program that is not there, which is what a misspelled `--mvm` gives.
         */
        const mvm = join(folder.bins, 'a-program-that-was-never-written',);
        /**
         What the command printed.
         */
        const ran = await runTheCommand({
          words: [`--mvm=${mvm}`, '--backend=ovh', `--checkout-folder=${folder.path}`,],
          folder,
        },);
        expect(ran.status,).not.toBe(0,);
        expect(ran.stdout,).toContain('LISTING FAILED, NO COUNT | listing exit -1 |');
        // The runner's own words stand where a stream would, because a program that never ran printed nothing on either.
        expect(ran.stdout,).toContain('ENOENT',);
        expect(ran.stdout,).not.toContain('the program wrote no line on its error stream',);
      },
    },),
  ],
},);
