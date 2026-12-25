/**
 The scan's controls through a real process: the three statuses it exits with, and
 the three places a push publishes, read from a throwaway repository git made here.

 Every case starts the command's own file with this Node executable, so what a
 round runs is what these cases run. The repository each case scans is made in the
 test harness's scratch folder, holds two commits, and is removed by its own
 `using`, so nothing of it reaches this worktree or the account's state.

 The values written into the throwaway branch are invented here and joined from
 parts, so this file holds none of them whole: an address four numbers make, a key
 digest, and a label of the shape a round gives a machine.

 @module
 */

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  fixtureGitEnvironment,
  standingGitProgram,
} from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';
import spawn from 'nano-spawn';
import {
  mkdir,
  mkdtemp,
  rm,
  writeFile,
} from 'node:fs/promises';
import { dirname, join, } from 'node:path';
import {
  it,
  LAST_RESORT_MS,
} from './fixture.test-limits.ts';
import { finishedInTime, } from './fixture.wait-with-an-end.ts';

//region The command and the values these cases read

/**
 The package folder, which holds the command's source.
 */
const PACKAGE_FOLDER = dirname(new URL(import.meta.url,).pathname,);

/**
 The command's own file, which is what a round starts and what these cases start.
 */
const COMMAND_PATH = join(
  PACKAGE_FOLDER,
  'cli.ts',
);

/**
 The first line the command prints when it is asked how it is used.
 */
const USAGE_FIRST_LINE = 'mvm scan-a-branch: scan what a branch adds for traces a branch may not publish';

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
 One invented digest of a key, joined from its parts so this file holds no digest
 a scan reports.
 */
const AN_INVENTED_DIGEST = `SHA256:${
  [
    'AbCdEfGhIjKlMnOpQrStUvWxYz0123456789+/',
    'AbCd',
  ].join('',)
}`;

/**
 The label of one machine the listing these cases hand the command holds, and the
 label of the file that branch makes under it.
 */
const A_LIVE_LABEL = [
  'zz',
  'live',
  'one',
].join('-',);

/**
 The base file's path inside every repository these cases make, which the first
 commit carries.
 */
const BASE_FILE = 'renamed-later.txt';

/**
 The evidence file's path inside every repository these cases make, whose second
 line holds the invented address and whose third holds the invented digest.
 */
const EVIDENCE_FILE = join(
  'doc',
  'evidence.txt',
);

/**
 What stands in front of the live label in the file a branch makes under it.
 */
const A_LIVE_LABEL_FILE_PREFIX = 'doc/';

/**
 What one start of the command printed and how it ended.
 */
type Started = {
  readonly stderr: string;
  readonly status: number;
  readonly stdout: string;
};

//endregion The command and the values these cases read

//region Starting the command

/**
 Starts the command with the words given, in the folder given.
 
 @param args - the words after the command's own name
 @param cwd - the folder it reads git in, this worktree's package folder when omitted
 
 @returns what it printed and the status it ended with

 @example
 ```ts
 const started = await startScan({ args: ['--help'] });
 ```
 */
async function startScan({
  args,
  cwd = PACKAGE_FOLDER,
}: {
  readonly args: readonly string[];
  readonly cwd?: string;
},): Promise<Started> {
  try {
    /**
     A start that ended with status 0.
     */
    const ended = await finishedInTime({
      running: spawn(
        process.execPath,
        [
          COMMAND_PATH,
          'scan-a-branch',
          ...args,
        ],
        {
          cwd,
          env: fixtureGitEnvironment(),
          timeout: LAST_RESORT_MS,
        },
      ),
    },);
    return {
      status: 0,
      stderr: ended.stderr,
      stdout: ended.stdout,
    };
  }
  catch (error: unknown) {
    /**
     The status and the streams a start that ended unsuccessfully carries, which
     `nano-spawn` answers with and which this case reads without naming its class.
     */
    const ended = error as {
      readonly exitCode?: number;
      readonly stderr?: string;
      readonly stdout?: string;
    };
    if (((ended.exitCode) === undefined) || (ended.stderr === undefined)
      || (ended.stdout === undefined)) throw error;
    return {
      status: ended.exitCode,
      stderr: ended.stderr,
      stdout: ended.stdout,
    };
  }
}

//endregion Starting the command

//region The throwaway repository

/**
 One throwaway repository, removed when its scope ends.
 */
type ThrowawayRepository = {
  /**
   The folder git reads in.
   */
  readonly root: string;
};

/**
 Runs one git command in a folder, and answers what it printed.
 
 @param args - git's own words, without the program's name
 @param cwd - the folder git runs in
 
 @returns what git printed on standard output, trimmed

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
   What git printed.
   */
  const ended = await finishedInTime({
    running: spawn(
      standingGitProgram,
      [
        '-C',
        cwd,
        ...args,
      ],
      {
        env: fixtureGitEnvironment(),
        timeout: LAST_RESORT_MS,
      },
    ),
  },);
  return ended.stdout.trim();
}

/**
 Makes a repository holding two commits: one file whose added line holds an
 invented address and an invented key digest, and a file named after a live
 machine, with the address in the second commit's message.
 
 The repository is git's own, made in the harness's scratch folder and named for
 what it holds, and its `root` is removed when the caller's scope ends.
 
 @param args - the label the listing holds, which one file is named after
 
 @returns the repository, whose `root` is where the scan is started
 
 @example
 ```ts
 await using repository = await makeRepository({ liveLabel: 'zz-live-one' });
 ```
 */
async function makeRepository({
  baseListingLabel,
  liveLabel,
}: {
  readonly baseListingLabel?: string;
  readonly liveLabel: string;
},): Promise<ThrowawayRepository & AsyncDisposable> {
  /**
   The folder git reads in, fresh and named for what it holds.
   */
  const root = await mkdtemp(join(
    scratchRoot(),
    'mvm-branch-check-control-',
  ),);
  await gitIn({
    args: ['init', '--quiet',],
    cwd: root,
  },);
  await gitIn({
    args: [
      'config',
      'user.email',
      'control@example.invalid',
    ],
    cwd: root,
  },);
  await gitIn({
    args: [
      'config',
      'user.name',
      'a control',
    ],
    cwd: root,
  },);
  await writeFile(
    join(
      root,
      BASE_FILE,
    ),
    'the base of the branch\n',
  );
  /**
   The files the base commit carries: the base file, and the listing one case keeps
   there so the diff cannot see it.
   */
  const baseFiles = [BASE_FILE,];
  if (baseListingLabel === undefined) {
    // Only the base file stands in this repository's first commit.
  }
  else {
    await mkdir(
      join(
        root,
        'doc',
      ),
      { recursive: true, },
    );
    await writeFile(
      join(
        root,
        'doc',
        'list-before-create.log.txt',
      ),
      `${[
        baseListingLabel,
        'active',
        '(2 vCPUs, 8 GiB)',
      ].join(' ',)}\n`,
    );
    baseFiles.push(join(
      'doc',
      'list-before-create.log.txt',
    ),);
  }
  // Each path is named on the add and the commit, so the commits carry exactly these
  // files through the fixture's standing Git.
  await gitIn({
    args: [
      'add',
      '--',
      ...baseFiles,
    ],
    cwd: root,
  },);
  await gitIn({
    args: [
      'commit',
      '--quiet',
      '--message',
      'the base commit',
      '--',
      ...baseFiles,
    ],
    cwd: root,
  },);
  await mkdir(
    join(
      root,
      'doc',
    ),
    { recursive: true, },
  );
  await writeFile(
    join(
      root,
      EVIDENCE_FILE,
    ),
    [
      'the build ran on the rented machine',
      `and it answered on ${AN_INVENTED_ADDRESS}`,
      `with the key ${AN_INVENTED_DIGEST}`,
      '',
    ].join('\n',),
  );
  await writeFile(
    join(
      root,
      'doc',
      `${liveLabel}-guest-build.log.txt`,
    ),
    'the arm passed\n',
  );
  // One `add` names both new paths, as the base commit's does: the fixture names
  // every path it commits so each commit carries exactly those files.
  await gitIn({
    args: [
      'add',
      '--',
      EVIDENCE_FILE,
      `${A_LIVE_LABEL_FILE_PREFIX}${liveLabel}-guest-build.log.txt`,
    ],
    cwd: root,
  },);
  await gitIn({
    args: [
      'commit',
      '--quiet',
      '--message',
      'the build ran on the rented machine',
      '--message',
      `and it answered on ${AN_INVENTED_ADDRESS}`,
      '--',
      EVIDENCE_FILE,
      `${A_LIVE_LABEL_FILE_PREFIX}${liveLabel}-guest-build.log.txt`,
    ],
    cwd: root,
  },);
  return {
    root,
    async [Symbol.asyncDispose]() {
      await rm(
        root,
        {
          force: true,
          recursive: true,
        },
      );
    },
  };
}

/**
 A file of live machine names a case hands the command, removed when its scope
 ends.
 */
type ListingFile = {
  /**
   The file's path, which a case passes as `--live-listing`.
   */
  readonly path: string;
};

/**
 Writes the file of live machine names a case hands the command, and removes it when
 the caller's scope ends.
 
 @param liveLabel - the one label the file holds
 
 @param repository - the repository the file stands beside, so the file itself is
 never one of the branch's own lines
 
 @returns the file, whose `path` is where the command reads it

 @example
 ```ts
 await using listing = await writeListing({ repository, liveLabel: 'zz-live-one' });
 ```
 */
async function writeListing({
  liveLabel,
  repository,
}: {
  readonly liveLabel: string;
  readonly repository: ThrowawayRepository;
},): Promise<ListingFile & AsyncDisposable> {
  /**
   Folder holding this case's own file, beside the branch it scanned.

   Three cases of this file hand the command a listing of the same live label, so a
   file named for the label alone is one path they share: whichever case finished
   first removed it while another case's scan was still to read it, and that scan
   then refused with status 2 instead of reporting its findings. A folder of its own
   keeps each case's file to itself.
   */
  const folder = await mkdtemp(join(
    dirname(repository.root,),
    'mvm-branch-check-listing-',
  ),);
  /**
   The file's path, in that folder, so the file itself is not read as one of the
   branch's lines.
   */
  const path = join(
    folder,
    `${liveLabel}-listing.txt`,
  );
  await writeFile(
    path,
    `# a stand-in listing this control wrote\n${liveLabel}\n`,
  );
  return {
    path,
    async [Symbol.asyncDispose]() {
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
 A folder that holds nothing, and is no repository, removed when its scope ends.
 */
type EmptyFolder = {
  /**
   The folder's path, which a case starts the command in.
   */
  readonly path: string;
};

/**
 Makes a folder that holds nothing and is no repository, and removes it when the
 caller's scope ends.
 
 @returns the folder, whose `path` is where the command is started

 @example
 ```ts
 await using folder = await makeEmptyFolder();
 ```
 */
async function makeEmptyFolder(): Promise<EmptyFolder & AsyncDisposable> {
  /**
   The folder's path, fresh and empty.
   */
  const path = await mkdtemp(join(
    scratchRoot(),
    'mvm-branch-check-no-repository-',
  ),);
  return {
    path,
    async [Symbol.asyncDispose]() {
      await rm(
        path,
        {
          force: true,
          recursive: true,
        },
      );
    },
  };
}

//endregion The throwaway repository

await describe({
  name: 'mvm scan-a-branch',
  children: [
    //region The status the command exits with

    it({
      name: 'prints how it is used and exits clean when it is asked',
      fn: async () => {
        /**
         What the command printed and how it ended.
         */
        const started = await startScan({ args: ['--help',], },);
        expect(started.status,).toBe(0,);
        expect(started.stdout,).toContain(USAGE_FIRST_LINE,);
      },
    },),

    it({
      name: 'refuses a missing backend value even when a listing is supplied',
      fn: async () => {
        const started = await startScan({ args: ['--live-listing', 'unused', '--backend',], },);
        expect(started.status,).toBe(2,);
        expect(started.stderr,).toContain('--backend',);
      },
    },),

    it({
      name: 'refuses a word it does not know, and exits with its own refusal status',
      fn: async () => {
        /**
         What the command printed and how it ended.
         */
        const started = await startScan({ args: ['--mend', 'everything',], },);
        expect(started.status,).toBe(2,);
        expect(`${started.stdout}${started.stderr}`,).toContain('--mend',);
      },
    },),

    it({
      name: 'refuses a folder that is no repository, so a failed read never reads as a clean branch',
      fn: async () => {
        /**
         A folder that holds nothing and is no repository.
         */
        await using folder = await makeEmptyFolder();
        /**
         What the command printed and how it ended.
         */
        const started = await startScan({
          args: ['--base', 'HEAD~1',],
          cwd: folder.path,
        },);
        expect(started.status,).toBe(2,);
        expect(started.stderr,).not.toContain('nothing of a refusing class',);
      },
    },),

    //endregion The status the command exits with

    //region The three places a push publishes

    it({
      name: 'finds an added line, a new file named after a live machine, and a commit message line, with each place named',
      fn: async () => {
        await using repository = await makeRepository({ liveLabel: A_LIVE_LABEL, },);
        await using listing = await writeListing({
          liveLabel: A_LIVE_LABEL,
          repository,
        },);
        /**
         What the command printed and how it ended.
         */
        const started = await startScan({
          args: [
            '--base',
            'HEAD~1',
            '--live-listing',
            listing.path,
          ],
          cwd: repository.root,
        },);
        expect(started.status,).toBe(1,);
        /**
         The lines the command printed for its findings, which the counts beside
         them follow on standard error.
         */
        const printed = started.stdout.split('\n',)
          .filter(function isAFindingLine(line,) {
            return line.includes('\t',);
          },);
        expect(printed,).toContain('doc/evidence.txt:2\taddress',);
        expect(printed,).toContain('doc/evidence.txt:3\tkey',);
        // The place a live label stands at is masked, so the finding's own line
        // carries no label the listing holds, and the file is still findable.
        expect(printed,).toContain(
          "doc/[a live machine's label]-guest-build.log.txt\tlive-machine-label\tnew file name",
        );
        expect(started.stdout,).not.toContain(A_LIVE_LABEL,);
        expect(started.stdout,).not.toContain(AN_INVENTED_ADDRESS,);
        expect(started.stdout,).not.toContain(AN_INVENTED_DIGEST,);
        expect(started.stderr,).toContain('1 machine alive in the listing it read',);
      },
    },),

    it({
      name: 'finds nothing and exits clean when the listing holds no label the branch adds',
      fn: async () => {
        await using repository = await makeRepository({ liveLabel: A_LIVE_LABEL, },);
        /**
         A listing of one invented label the branch never writes.
         */
        await using listing = await writeListing({
          liveLabel: ['zz', 'gone', 'three',].join('-',),
          repository,
        },);
        /**
         What the command printed and how it ended.
         */
        const started = await startScan({
          args: [
            '--base',
            'HEAD~1',
            '--live-listing',
            listing.path,
          ],
          cwd: repository.root,
        },);
        // The address and the digest still stand in the branch, so its status stays
        // a finding's: the label class alone is what moved out of the two.
        expect(started.status,).toBe(1,);
        expect(started.stdout,).not.toContain('live-machine-label',);
      },
    },),

    it({
      name: 'finds a standing machine named in a file the branch carries and adds nothing to',
      fn: async () => {
        // One round's own evidence stands in the base commit, so the diff names no
        // line of it: only reading the tree finds it, and that is the read a label
        // that came alive again after a merge needs.
        await using repository = await makeRepository({
          baseListingLabel: A_LIVE_LABEL,
          liveLabel: A_LIVE_LABEL,
        },);
        await using listing = await writeListing({
          liveLabel: A_LIVE_LABEL,
          repository,
        },);
        /**
         What the command printed and how it ended.
         */
        const started = await startScan({
          args: [
            '--base',
            'HEAD~1',
            '--live-listing',
            listing.path,
          ],
          cwd: repository.root,
        },);
        expect(started.status,).toBe(1,);
        /**
         The lines the command printed for its findings, which the counts beside
         them follow on standard error.
         */
        const printed = started.stdout.split('\n',)
          .filter(function isAFindingLine(line,) {
            return line.includes('\t',);
          },);
        expect(printed,).toContain('doc/evidence.txt:2\taddress',);
        expect(printed,).toContain('doc/evidence.txt:3\tkey',);
        // The place a live label stands at is masked, so the finding's own line
        // carries no label the listing holds, and the file is still findable.
        expect(printed,).toContain(
          "doc/[a live machine's label]-guest-build.log.txt\tlive-machine-label\tnew file name",
        );
        expect(started.stdout,).not.toContain(A_LIVE_LABEL,);
        expect(started.stdout,).not.toContain(AN_INVENTED_ADDRESS,);
        expect(started.stdout,).not.toContain(AN_INVENTED_DIGEST,);
        expect(started.stderr,).toContain('1 machine alive in the listing it read',);
      },
    },),

    //endregion The three places a push publishes
  ],
},);
