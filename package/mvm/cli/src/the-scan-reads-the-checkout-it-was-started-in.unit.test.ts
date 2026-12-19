/**
 The scan asks Git where a round's task asks it from, and about the checkout the
 round works in: a folder below the top of a worktree of a made-up repository, under
 this repository's own Git wrapper.

 The command's README gives it as `pants --no-pantsd run //package/mvm/cli:scan.branch -- ...`, and
 `mise` runs a package task in the package's own folder, which is several folders
 below the top of the checkout. On 2026-11-30 the merging session ran exactly that
 line in a round's worktree and the scan ended with its refusal status and scanned
 nothing: this repository's `git` is its own wrapper, and its `require-root` policy
 refuses every Git command whose working folder is not the top of the repository
 (`doc/troubleshooting/cli-git-require-root-refuses-a-tools-git-question.md`). The
 scan asked Git in the folder it was started in, and asked it about that folder's own
 part of the tree.

 So this file holds the two controls that would have caught it, each of them started
 where a round starts the command:

 - through its own `mise` task, in a folder of a worktree that holds a `mise.toml`
   naming `node <the command's file>`, which is the shape the package's task has;
 - directly, in a folder below the worktree's top, with the whole tree read.

 Both read a tree that holds two files naming the same live machine, one in the
 worktree's branch and one only the checkout carries: the finding names the
 worktree's file and never the checkout's, so a scan that read the checkout the
 worktree was made from fails these cases.

 The repository, the worktree and the listing are made under the test harness's
 scratch folder and removed by their own `using`, so nothing of them reaches this
 worktree. The values written into the made-up branch are invented here and joined
 from their parts, and the provider is never called: the listing is a file this file
 writes.

 What the second control rests on: a machine where `git` is this repository's
 wrapper, which is where a round runs. Where `git` is a plain Git, the same case runs
 again with a `PATH` that offers no wrapper, which is the state the container gate
 runs in, and the trigger that decided it is measured and reported
 (`doc/troubleshooting/cli-git-require-root-refuses-a-tools-git-question.md`).

 @module
 */

import { spawn, } from 'node:child_process';
import {
  mkdir,
  mkdtemp,
  realpath,
  rm,
  writeFile,
} from 'node:fs/promises';
import { dirname, join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  environmentAFixtureChildMayInherit,
  fixtureGitEnvironment,
  standingGitProgram,
} from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';

import { pathExists, } from '../dist/final/node/index.mjs';

//region The command and the values these cases read

/**
 The package folder, which holds the command's own file.
 */
const PACKAGE_FOLDER = dirname(new URL(import.meta.url,).pathname,);

/**
 The command's own file, which is what a round starts and what these cases start.
 */
const COMMAND_PATH = join(
  PACKAGE_FOLDER,
  'scan-a-branch.ts',
);

/**
 How long one start of the command or of `git` may take: a fixture repository of four
 files answers in under a second, and a loaded machine stretches that to seconds.
 */
const START_MILLISECONDS = 180_000;

/**
 The name `mise` gives a task's own folder in the environment, which a `mise` started
 from inside a task must not inherit from the task that started it.
 */
const MISE_ENVIRONMENT_PREFIX = 'MISE_';

/**
 A wrapper's own file name, which a path offering it as `git` carries: this
 repository's wrapper is installed under that name
 (`package/git-policy/cli`).
 */
const WRAPPER_FILE_NAME = 'monochromatic-git-policy-cli';

/**
 The separator of a `PATH` value.
 */
const PATH_SEPARATOR = ':';

/**
 The name of the executable a `PATH` offers Git through.
 */
const GIT_FILE_NAME = 'git';

/**
 One invented address, joined from its own numbers so this file holds no address a
 scan reports.
 */
const AN_INVENTED_ADDRESS = [
  '111',
  '222',
  '33',
  '44',
].join('.',);

/**
 The label of the one machine the listing these cases hand the command holds: a
 round's own shape, which no round's machine carries, joined from its parts.
 */
const A_LIVE_LABEL = [
  'zz',
  'scan',
  'control',
].join('-',);

/**
 The file each of the two trees carries a line of, naming the live machine: the
 worktree's branch carries this one, and the checkout the worktree was made from
 carries {@link A_FILE_ONLY_THE_CHECKOUT_CARRIES}.
 */
const A_FILE_THE_WORKTREE_CARRIES = 'doc/kept-before.txt';

/**
 The file only the checkout carries, which a scan reading the checkout instead of the
 worktree reports instead.
 */
const A_FILE_ONLY_THE_CHECKOUT_CARRIES = 'doc/main-only.txt';

/**
 The file the made-up branch adds, whose line holds the invented address.
 */
const THE_EVIDENCE_FILE = 'doc/evidence.txt';

/**
 The folder, inside the worktree, that holds the `mise.toml` naming the command: the
 shape of this package's own folder, which is where `mise` runs its task.
 */
const THE_TASK_FOLDER = join(
  'package',
  'mvm',
  'cli',
);

/**
 The task's own name, as the package's `mise.toml` names it.
 */
const THE_TASK_NAME = 'scan:branch';

//endregion The command and the values these cases read

//region Starting a command

/**
 What one start printed and how it ended.
 */
type Started = {
  readonly stderr: string;
  readonly status: number;
  readonly stdout: string;
};

/**
 Starts a program to completion in a folder, with the environment given on top of
 this process's own.
 
 The environment is handed whole rather than added to, because a `mise` started from
 inside a `mise` task must not inherit the names that say which task it is in: those
 would point it at the task that started it instead of the fixture's own.
 
 @param program - the executable to start

 @param args - its own words

 @param cwd - the folder it runs in

 @param environment - the whole environment it runs with

 @param withoutMiseNames - whether the names `mise` uses to say which task a process
 is in are left out of the environment it inherits

 @returns what it printed and the status it ended with

 @example
 ```ts
 const started = await startCommand({ program: 'git', args: ['-C', root, 'status'], cwd: root });
 ```
 */
async function startCommand({
  program,
  args,
  cwd,
  environment,
  withoutMiseNames = false,
}: {
  readonly program: string;
  readonly args: readonly string[];
  readonly cwd: string;
  readonly environment?: NodeJS.ProcessEnv;
  readonly withoutMiseNames?: boolean;
},): Promise<Started> {
  /**
   The environment the program runs with: this process's own, without the names a
   task's own `mise` must not see, and with what the caller named on top.
   */
  const inherited: Record<string, string> = {};
  for (const [name, value,] of Object.entries(environmentAFixtureChildMayInherit(),)) {
    if (value === undefined) continue;
    if (withoutMiseNames && name.startsWith(MISE_ENVIRONMENT_PREFIX,)) continue;
    inherited[name] = value;
  }
  /**
   The program's whole environment.
   */
  const whole: NodeJS.ProcessEnv = {
    ...inherited,
    ...environment,
  };
  return await new Promise<Started>(function waitForTheEnd(resolve,) {
    /**
     The started program.
     */
    const child = spawn(
      program,
      [...args,],
      {
        cwd,
        env: whole,
        signal: AbortSignal.timeout(START_MILLISECONDS,),
        stdio: [
          'ignore',
          'pipe',
          'pipe',
        ],
      },
    );
    /**
     Everything the program printed so far, by stream.
     */
    const printed = {
      stderr: '',
      stdout: '',
    };
    child.stdout.setEncoding('utf8',);
    child.stderr.setEncoding('utf8',);
    child.stdout.on('data', function keepStdout(chunk: string,) {
      printed.stdout += chunk;
    },);
    child.stderr.on('data', function keepStderr(chunk: string,) {
      printed.stderr += chunk;
    },);
    // A program that could not start at all reports that here, and the case that
    // started it reads it as stderr rather than as a crash of this suite.
    child.on('error', function keepTheError(error,) {
      printed.stderr += `${error.message}\n`;
    },);
    child.on('close', function report(status,) {
      resolve({
        status: status ?? Number.NaN,
        stderr: printed.stderr,
        stdout: printed.stdout,
      },);
    },);
  },);
}

/**
 Runs one Git command in a folder, and answers what it printed.
 
 @param args - Git's own words, without the program's name

 @param cwd - the folder Git runs in
 
 @returns what Git printed on standard output, trimmed

 @throws Error when Git did not end with status 0, naming what it printed

 @example
 ```ts
 await gitIn({ args: ['status', '--porcelain'], cwd: repository.root });
 ```
 */
async function gitIn({
  args,
  cwd,
}: {
  readonly args: readonly string[];
  readonly cwd: string;
},): Promise<string> {
  /**
   What Git printed and how it ended.
   */
  const started = await startCommand({
    program: standingGitProgram,
    args: [
      '-C',
      cwd,
      ...args,
    ],
    cwd,
    environment: fixtureGitEnvironment(),
  },);
  if (started.status !== 0) {
    throw new Error(
      `git ${args.join(' ',)} ended with status ${String(started.status,)}: ${started.stderr}`,
    );
  }
  return started.stdout.trim();
}

//endregion Starting a command

//region A `PATH` that offers no wrapper

/**
 Whether a folder offers this repository's wrapper as `git`.
 
 @param folder - one folder of a `PATH` value

 @returns whether the `git` that folder offers is the wrapper

 @example
 ```ts
 await offersTheWrapper('/home/user/.local/bin');
 ```
 */
async function offersTheWrapper(folder: string,): Promise<boolean> {
  /**
   The file the folder offers as `git`.
   */
  const offered = join(
    folder,
    GIT_FILE_NAME,
  );
  // A folder that offers no `git` at all decides nothing, and the next one answers.
  if (!(await pathExists(offered,))) return false;
  /**
   That file, with every link followed.
   */
  const followed = await realpath(offered,);
  return followed.includes(WRAPPER_FILE_NAME,);
}

/**
 The same `PATH` value with every folder that offers this repository's wrapper as
 `git` left out, so a `git` looked up through it is a plain Git.
 
 @param pathValue - the `PATH` value to read
 
 @returns the `PATH` value without a folder offering the wrapper

 @example
 ```ts
 await pathWithoutTheWrapper(process.env.PATH ?? '');
 ```
 */
async function pathWithoutTheWrapper(pathValue: string,): Promise<string> {
  /**
   The folders of the value, in the order a lookup reads them.
   */
  const folders = pathValue.split(PATH_SEPARATOR,);
  /**
   Whether each folder offers the wrapper, read in the order the lookup does.
   */
  const wrappers = await Promise.all(folders.map(offersTheWrapper,),);
  return folders.filter(function keepsAPlainGit(_folder, index,) {
    return wrappers[index] !== true;
  },)
    .join(PATH_SEPARATOR,);
}

//endregion A `PATH` that offers no wrapper

//region The made-up repository, its worktree and its listing

/**
 A made-up repository with a worktree of it, and the listing these cases hand the
 command, removed when the caller's scope ends.
 */
type MadeUpRound = {
  /**
   The listing of live machine names, which stands outside both folders.
   */
  readonly listingPath: string;
  /**
   The worktree, which is what a round works in.
   */
  readonly worktree: string;
};

/**
 Makes a repository holding one commit, makes a worktree of it, and gives the worktree
 one commit of its own: an added line naming an invented address, a commit message
 line naming it too, and a `mise.toml` that names the command as this package's task
 does.
 
 The commit the worktree starts from carries a file naming the live machine, and the
 checkout carries a second such file the worktree's branch never receives, so a scan
 that reads the checkout instead of the worktree names that second file.
 
 @returns the worktree and the listing, removed when the caller's scope ends

 @throws Error when Git refuses one of the steps that make the fixture

 @example
 ```ts
 await using round = await makeARound();
 ```
 */
async function makeARound(): Promise<MadeUpRound & AsyncDisposable> {
  /**
   The folder every folder of this fixture stands in, fresh and named for what it
   holds.
   */
  const folder = await mkdtemp(join(
    scratchRoot(),
    'the-scan-reads-the-checkout-it-was-started-in-',
  ),);
  /**
   The checkout the worktree is made from, which stands for the main checkout.
   */
  const checkout = join(
    folder,
    'the-checkout',
  );
  /**
   The worktree a round works in.
   */
  const worktree = join(
    folder,
    'the-rounds-worktree',
  );
  /**
   The listing of live machine names, which stands outside both folders so the scan
   never reads it as one of the branch's own lines.
   */
  const listingPath = join(
    folder,
    'live-listing.txt',
  );
  await mkdir(
    checkout,
    { recursive: true, },
  );
  await gitIn({
    args: [
      'init',
      '--quiet',
      '--initial-branch=main',
    ],
    cwd: checkout,
  },);
  await gitIn({
    args: [
      'config',
      'user.email',
      'control@example.invalid',
    ],
    cwd: checkout,
  },);
  await gitIn({
    args: [
      'config',
      'user.name',
      'a control',
    ],
    cwd: checkout,
  },);
  await mkdir(
    join(
      checkout,
      'doc',
    ),
    { recursive: true, },
  );
  await writeFile(
    join(
      checkout,
      'base.txt',
    ),
    'the base of the branch\n',
  );
  await writeFile(
    join(
      checkout,
      A_FILE_THE_WORKTREE_CARRIES,
    ),
    `the build ran on ${A_LIVE_LABEL}\n`,
  );
  // The fixture's Git is the standing Git, which commits only paths it knows: each
  // path is added first and then named on the commit, so the commit carries exactly
  // these two files.
  await gitIn({
    args: [
      'add',
      '--',
      'base.txt',
      A_FILE_THE_WORKTREE_CARRIES,
    ],
    cwd: checkout,
  },);
  await gitIn({
    args: [
      'commit',
      '--quiet',
      '--message',
      'the base commit',
      '--',
      'base.txt',
      A_FILE_THE_WORKTREE_CARRIES,
    ],
    cwd: checkout,
  },);
  // The wrapper sends every branch creation through `git worktree add`, which is the
  // shape a round's worktree is made in.
  await gitIn({
    args: [
      'worktree',
      'add',
      '--quiet',
      worktree,
      '-b',
      'a-rounds-branch',
    ],
    cwd: checkout,
  },);
  // The checkout gains a second file naming the same machine, which the worktree's
  // branch never receives: a scan reading the checkout reads this one.
  await writeFile(
    join(
      checkout,
      A_FILE_ONLY_THE_CHECKOUT_CARRIES,
    ),
    `the same build ran on ${A_LIVE_LABEL}\n`,
  );
  await gitIn({
    args: [
      'add',
      '--',
      A_FILE_ONLY_THE_CHECKOUT_CARRIES,
    ],
    cwd: checkout,
  },);
  await gitIn({
    args: [
      'commit',
      '--quiet',
      '--message',
      'a file only the checkout carries',
      '--',
      A_FILE_ONLY_THE_CHECKOUT_CARRIES,
    ],
    cwd: checkout,
  },);
  /**
   The folder of the worktree the task's own `mise.toml` stands in.
   */
  const taskFolder = join(
    worktree,
    THE_TASK_FOLDER,
  );
  await mkdir(
    taskFolder,
    { recursive: true, },
  );
  await mkdir(
    join(
      worktree,
      'doc',
    ),
    { recursive: true, },
  );
  await writeFile(
    join(
      taskFolder,
      'mise.toml',
    ),
    [
      `[tasks."${THE_TASK_NAME}"]`,
      'description = "Scan what this branch adds for the traces of a rented machine, before it is pushed"',
      `run = "node ${COMMAND_PATH}"`,
      '',
    ].join('\n',),
  );
  await writeFile(
    join(
      worktree,
      THE_EVIDENCE_FILE,
    ),
    [
      'the build ran on the rented machine',
      `and it answered on ${AN_INVENTED_ADDRESS}`,
      '',
    ].join('\n',),
  );
  await gitIn({
    args: [
      'add',
      '--',
      join(
        THE_TASK_FOLDER,
        'mise.toml',
      ),
      THE_EVIDENCE_FILE,
    ],
    cwd: worktree,
  },);
  await gitIn({
    args: [
      'commit',
      '--quiet',
      '--message',
      'the arm ran in the guest',
      '--message',
      `and it answered on ${AN_INVENTED_ADDRESS}`,
      '--',
      join(
        THE_TASK_FOLDER,
        'mise.toml',
      ),
      THE_EVIDENCE_FILE,
    ],
    cwd: worktree,
  },);
  await writeFile(
    listingPath,
    `# a stand-in listing this control wrote\n${A_LIVE_LABEL}\n`,
  );
  return {
    listingPath,
    worktree,
    async [Symbol.asyncDispose]() {
      // The worktree's registration belongs to the checkout, so it is removed through
      // it, and the folder the fixture stands in goes with everything in it.
      await gitIn({
        args: [
          'worktree',
          'remove',
          '--force',
          worktree,
        ],
        cwd: checkout,
      },);
      await rm(
        folder,
        {
          force: true,
          recursive: true,
        },
      );
    },
  };
}

/**
 The words a case hands the command: the range its own fixture holds, and the listing
 it wrote.
 
 @param round - the fixture the command reads
 
 @returns the words after the command's own name

 @example
 ```ts
 const args = wordsFor(round);
 ```
 */
function wordsFor(round: MadeUpRound,): readonly string[] {
  return [
    '--base',
    'HEAD~1',
    '--head',
    'HEAD',
    '--live-listing',
    round.listingPath,
  ];
}

/**
 The findings one start printed, one line each, without the counts that follow them
 on standard error.
 
 @param started - what one start of the command printed

 @returns the lines that name a place and a class

 @example
 ```ts
 const findings = findingsOf(started);
 ```
 */
function findingsOf(started: Started,): readonly string[] {
  return started.stdout.split('\n',)
    .filter(function isAFindingLine(line,) {
      return line.includes('\t',);
    },);
}

//endregion The made-up repository, its worktree and its listing

await describe({
  name: 'the scan started where a round starts it',
  children: [
    //region From the worktree's top

    it({
      name: 'finds the branch\'s added line, its commit message line, and the live machine in the tree the worktree carries, when it is started at the worktree\'s top',
      fn: async () => {
        await using round = await makeARound();
        /**
         What the command printed and how it ended.
         */
        const started = await startCommand({
          program: process.execPath,
          args: [
            COMMAND_PATH,
            ...wordsFor(round),
          ],
          cwd: round.worktree,
        },);
        expect(started.status,).toBe(1,);
        /**
         The findings the start printed.
         */
        const findings = findingsOf(started,);
        expect(findings,).toContain(`${THE_EVIDENCE_FILE}:2\taddress`,);
        expect(findings,).toContain(`${A_FILE_THE_WORKTREE_CARRIES}:1\tlive-machine-label\tin the tree`,);
        // The message's own line 3 holds the address: the subject stands on line 1,
        // the blank line between them on line 2.
        expect(findings.filter(function namesTheAddressInTheMessage(line,) {
          return line.startsWith('commit ',) && line.endsWith(':3\taddress\tcommit message',);
        },),).toHaveLength(1,);
        // The file only the checkout carries names the same machine, and stands in no
        // line this branch publishes.
        expect(started.stdout,).not.toContain(A_FILE_ONLY_THE_CHECKOUT_CARRIES,);
      },
    },),

    //endregion From the worktree's top

    //region From a folder below it, which is where a package task runs

    it({
      name: 'answers the same findings from a folder below the worktree\'s top, where this package\'s own task runs',
      fn: async () => {
        await using round = await makeARound();
        /**
         What the command printed when it was started at the worktree's top.
         */
        const fromTheTop = await startCommand({
          program: process.execPath,
          args: [
            COMMAND_PATH,
            ...wordsFor(round),
          ],
          cwd: round.worktree,
        },);
        /**
         What the command printed when it was started in the folder the task's own
         `mise.toml` stands in.
         */
        const fromTheTaskFolder = await startCommand({
          program: process.execPath,
          args: [
            COMMAND_PATH,
            ...wordsFor(round),
          ],
          cwd: join(
            round.worktree,
            THE_TASK_FOLDER,
          ),
        },);
        expect(fromTheTaskFolder.status,).toBe(fromTheTop.status,);
        expect(findingsOf(fromTheTaskFolder,),).toEqual(findingsOf(fromTheTop,),);
        // The wrapper's own refusal, which is what the command ended with before the
        // fix, never stands in a scan that was made.
        expect(fromTheTaskFolder.stderr,).not.toContain('require-root',);
      },
    },),

    it({
      name: 'answers the same findings from a folder below the worktree\'s top through a PATH that offers no wrapper, which is the state the container gate runs in',
      fn: async () => {
        await using round = await makeARound();
        /**
         What the command printed when it was started at the worktree's top.
         */
        const fromTheTop = await startCommand({
          program: process.execPath,
          args: [
            COMMAND_PATH,
            ...wordsFor(round),
          ],
          cwd: round.worktree,
        },);
        /**
         The `PATH` this case hands the command: this process's own, without a folder
         that offers the wrapper as `git`.
         */
        const path = await pathWithoutTheWrapper(process.env.PATH ?? '',);
        /**
         What the command printed when it was started in the folder the task's own
         `mise.toml` stands in, with a plain Git on its `PATH`.
         */
        const withAPlainGit = await startCommand({
          program: process.execPath,
          args: [
            COMMAND_PATH,
            ...wordsFor(round),
          ],
          cwd: join(
            round.worktree,
            THE_TASK_FOLDER,
          ),
          environment: { PATH: path, },
        },);
        expect(findingsOf(withAPlainGit,),).toEqual(findingsOf(fromTheTop,),);
      },
    },),

    //endregion From a folder below it, which is where a package task runs

    //region Through the task the README gives

    it({
      name: 'scans through the task the README gives, which mise runs in the folder its own mise.toml stands in',
      fn: async () => {
        await using round = await makeARound();
        /**
         What the command printed when it was started at the worktree's top.
         */
        const fromTheTop = await startCommand({
          program: process.execPath,
          args: [
            COMMAND_PATH,
            ...wordsFor(round),
          ],
          cwd: round.worktree,
        },);
        /**
         What `mise run scan:branch -- ...` printed, started in the folder that holds
         the task's own `mise.toml`.
         */
        const started = await startCommand({
          program: 'mise',
          args: [
            'run',
            THE_TASK_NAME,
            '--',
            ...wordsFor(round),
          ],
          cwd: join(
            round.worktree,
            THE_TASK_FOLDER,
          ),
          withoutMiseNames: true,
        },);
        // A scan that could not be made ends with its own refusal status, 2, which is
        // what the README's own line ended with on 2026-11-30.
        expect(started.status,).toBe(1,);
        expect(findingsOf(started,),).toEqual(findingsOf(fromTheTop,),);
        expect(started.stderr,).not.toContain('require-root',);
      },
      timeout: START_MILLISECONDS,
    },),

    //endregion Through the task the README gives
  ],
},);
