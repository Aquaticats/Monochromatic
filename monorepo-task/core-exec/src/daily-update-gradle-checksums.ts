/**
 The daily update's writing of the Gradle library checksum files, on a rented machine.

 Writing a checksum file builds the Gradle project, which the update never does on this computer. Which builds' library
 declarations moved is asked here, which only reads and hashes files. The builds that did are written by
 `package/gradle/write-library-checksums` on a rented machine, in a checkout of the pushed commit, and the files it wrote
 are brought back into this repository, where the update's group commits them.

 A rented machine takes only a checkout with nothing uncommitted, and the main checkout often holds other people's work, so
 the commit is checked out once more beside it, under `.cache`, and removed when the machine is done.

 @module
 */

import {
  mkdir,
  mkdtempDisposable,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { setTimeout as pause, } from 'node:timers/promises';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import { isAncestorCommit, } from './daily-update-check-effects.ts';

/**
 Repository-relative path of the program that writes the checksum files.
 */
export const CHECKSUM_WRITER = 'package/gradle/write-library-checksums/src/write-library-checksums.ts';

/**
 Repository-relative path of one build's checksum file, below the build's folder.
 */
const CHECKSUM_FILE_IN_BUILD = 'gradle/verification-metadata.xml';

/**
 Folder of the rented machine the written files are copied to, one for each build and named for it, because a file
 brought back is named after the last part of its path and every build's file has the same name.
 */
const GUEST_COPIES = '/root/gradle-checksums';

/**
 The virtual processors and gibibytes of memory asked of the rented machine. On 2026-12-25 a machine of this size, with
 nothing prepared, wrote both builds' files in 494 seconds from the call to its end, the same bytes as the committed ones.
 */
const MACHINE_SIZE = {
  processors: '8',
  memoryGibibytes: '16',
} as const;

/**
 The providers asked for the machine, in this order: one that has no room, no credit or no answer passes the work on. A
 job started on a machine that then went away is started again at the next one, since nothing is written here before every
 file came back.
 */
export const RENTING_PLACES: readonly string[] = [
  'gcloud',
  'beam',
];

/**
 Longest one provider is waited for when the account's processors are taken, in seconds. The waits of all providers
 together are under the step's own bound, so that a wait ends with a refusal that names it, not with the step being
 stopped.
 */
const QUOTA_WAIT_SECONDS = '900';

/**
 How often the pushed commit is looked for, and the pause between two looks. The commit of the toolchain group is pushed
 by the commit service after the group has made it, and the rented machine fetches only pushed commits.
 */
export const PUSH_WAIT: {
  readonly looks: number;
  readonly pauseMs: number;
} = {
  looks: 60,
  pauseMs: 10_000,
};

/**
 One program to run.
 */
export type ProgramRequest = {
  /**
   The program.
   */
  readonly program: string;
  /**
   Its arguments.
   */
  readonly args: readonly string[];
  /**
   Its working folder.
   */
  readonly cwd: string;
  /**
   Whether what it prints goes to the journal as it comes, instead of back to the caller.
   */
  readonly shown?: boolean;
};

/**
 Runs one program to its end.

 @throws Error when it cannot start or exits with another status than zero
 */
export type RunProgram = (request: ProgramRequest,) => Promise<string>;

/**
 One build whose checksum file is due.
 */
export type DueBuild = {
  /**
   Its name, as the writing program names it.
   */
  readonly name: string;
  /**
   Its folder, from the repository root.
   */
  readonly folder: string;
};

/**
 The builds the writing program listed.

 @param listing - its output, a line each, the name, a tab and the folder

 @returns the builds

 @throws Error when a line names no folder

 @example
 ```ts
 dueBuildsIn('kotlinLinter\tpackage/linter/kotlin\n',);
 ```
 */
export function dueBuildsIn(listing: string,): readonly DueBuild[] {
  return listing.split('\n',)
    .filter(function hasText(line: string,): boolean {
      return line !== '';
    },)
    .map(function buildOf(line: string,): DueBuild {
      /**
       The build's name and folder.
       */
      const [name = '', folder = '',] = line.split('\t',);
      if ((name === '') || (folder === ''))
        throw new Error(`the writing program listed a line that names no build and folder: ${line}`,);
      return {
        name,
        folder,
      };
    },);
}

/**
 Does one piece of work at the first provider that carries it to its end.

 @param log - says in the journal why a provider was passed over

 @param work - the work, given the provider's name

 @throws Error naming every provider's reason when none did it

 @example
 ```ts
 await atTheFirstPlaceThatDoesIt({ log, work: async place => { await rentAt(place,); }, },);
 ```
 */
async function atTheFirstPlaceThatDoesIt({
  log,
  work,
}: {
  readonly log: (message: string,) => void;
  readonly work: (place: string,) => Promise<void>;
},): Promise<void> {
  /**
   Why each provider asked so far did not do it.
   */
  const reasons: string[] = [];
  for (const place of RENTING_PLACES) {
    try {
      // eslint-disable-next-line no-await-in-loop -- the next provider is asked only when this one did not do it
      await work(place,);
      return;
    }
    catch (error: unknown) {
      reasons.push(`${place}: ${caughtValueText(error,)}`,);
      log(`Not done at ${place}: ${caughtValueText(error,)}`,);
    }
  }
  throw new Error(`no provider wrote the Gradle checksum files: ${reasons.join('; ',)}`,);
}

/**
 The line the rented machine's shell reads: the writing of the due builds, then a copy of each written file under its
 build's name. The two checks at its start fail early and also tell the machine's preparation that the line needs the
 Rust toolchain and the Android SDK.

 @param builds - the due builds, at least one

 @returns the line

 @example
 ```ts
 guestLineOf([{ name: 'kotlinLinter', folder: 'package/linter/kotlin', },],);
 ```
 */
export function guestLineOf(builds: readonly DueBuild[],): string {
  return [
    'cargo --version',
    `test -x ${builds[0]
      ?.folder
      ?? ''}/gradlew`,
    `node ${CHECKSUM_WRITER} --moved`,
    `mkdir -p ${GUEST_COPIES}`,
    ...builds.map(function copyOf({
      name,
      folder,
    }: DueBuild,): string {
      return `cp ${folder}/${CHECKSUM_FILE_IN_BUILD} ${GUEST_COPIES}/${name}.xml`;
    },),
  ].join(' && ',);
}

/**
 Looks for a commit on the remote's `main` until it is there.

 @param run - runs a program

 @param repository - the repository

 @param commit - the commit

 @param wait - how often it is looked for and the pause between two looks

 @throws Error when the commit is not there after the last look

 @example
 ```ts
 await waitUntilPushed({ run, repository: '.', commit: 'abc', wait: PUSH_WAIT, },);
 ```
 */
async function waitUntilPushed({
  run,
  repository,
  commit,
  wait,
}: {
  readonly run: RunProgram;
  readonly repository: string;
  readonly commit: string;
  readonly wait: typeof PUSH_WAIT;
},): Promise<void> {
  /* oxlint-disable eslint/no-await-in-loop -- one look at a time, each after a pause. */
  for (let look = 0; look < wait.looks; look += 1) {
    /**
     The commit at the tip of the remote's `main`.
     */
    const [tip = '',] = (await run({
      program: 'git',
      args: [
        'ls-remote',
        'origin',
        'refs/heads/main',
      ],
      cwd: repository,
    },)).split('\t',);
    if ((tip === commit) || ((tip !== '') && (await isAncestorCommit({
      repository,
      ancestor: commit,
      descendant: tip,
    },))))
      return;
    await pause(wait.pauseMs,);
  }
  /* oxlint-enable eslint/no-await-in-loop */
  throw new Error(`commit ${commit} is not on origin's main, so no rented machine can build it. Push it; the next run writes the checksum files then.`,);
}

/**
 Writes the checksum file of each Gradle build whose library declarations moved, on a rented machine.

 @param repository - the repository

 @param run - runs a program

 @param log - tells the journal

 @param wait - how long the pushed commit is waited for

 @throws Error when a program fails; no checksum file of the repository has changed then

 @example
 ```ts
 await writeDueGradleChecksums({ repository: '.', run, log: console.log, },);
 ```
 */
export async function writeDueGradleChecksums({
  repository,
  run,
  log,
  wait = PUSH_WAIT,
}: {
  readonly repository: string;
  readonly run: RunProgram;
  readonly log: (message: string,) => void;
  readonly wait?: typeof PUSH_WAIT;
},): Promise<void> {
  /**
   The builds whose checksum file is due.
   */
  const builds = dueBuildsIn(await run({
    program: process.execPath,
    args: [
      CHECKSUM_WRITER,
      '--list-moved',
    ],
    cwd: repository,
  },),);
  if (builds.length === 0) {
    log('No Gradle build declares other libraries than its checksum file was written from.',);
    return;
  }
  /**
   The commit the builds are written from.
   */
  const commit = (await run({
    program: 'git',
    args: [
      'rev-parse',
      'HEAD',
    ],
    cwd: repository,
  },)).trim();
  /**
   Where the machine fetches the commit from.
   */
  const url = (await run({
    program: 'git',
    args: [
      'remote',
      'get-url',
      'origin',
    ],
    cwd: repository,
  },)).trim();
  await waitUntilPushed({
    run,
    repository,
    commit,
    wait,
  },);
  await mkdir(
    join(
      repository,
      '.cache',
    ),
    { recursive: true, },
  );
  /**
   The folder that holds the second checkout, removed with it.
   */
  await using scratch = await mkdtempDisposable(join(
    repository,
    '.cache',
    'gradle-checksums-',
  ),);
  /**
   The second checkout, which holds nothing uncommitted.
   */
  const checkout = join(
    scratch.path,
    'checkout',
  );
  await run({
    program: 'git',
    args: [
      'clone',
      '--quiet',
      '--no-checkout',
      '--shared',
      repository,
      checkout,
    ],
    cwd: repository,
  },);
  await run({
    program: 'git',
    args: [
      'remote',
      'set-url',
      'origin',
      url,
    ],
    cwd: checkout,
  },);
  await run({
    program: 'git',
    args: [
      'checkout',
      '--quiet',
      '--detach',
      commit,
    ],
    cwd: checkout,
  },);
  log(`Writing the Gradle checksum files of ${builds.map(function nameOf({ name, }: DueBuild,): string {
    return name;
  },)
    .join(' and ',)} on a rented machine, from commit ${commit}.`,);
  await atTheFirstPlaceThatDoesIt({
    log,
    async work(place: string,): Promise<void> {
      await run({
        program: 'mvm',
        args: [
          '--backend',
          place,
          'run-commit',
          '--prefix',
          'dg',
          '--name',
          'dg-gradle-checksums',
          '--vcpus',
          MACHINE_SIZE.processors,
          '--memory',
          MACHINE_SIZE.memoryGibibytes,
          '--quota-wait-seconds',
          QUOTA_WAIT_SECONDS,
          ...builds.flatMap(function pulled({ name, }: DueBuild,): readonly string[] {
            return [
              '--pull',
              `${GUEST_COPIES}/${name}.xml`,
            ];
          },),
          '--',
          guestLineOf(builds,),
        ],
        cwd: checkout,
        shown: true,
      },);
    },
  },);
  /**
   Every file that came back, read before the first one is written, so a missing one changes nothing.
   */
  const written = await Promise.all(builds.map(async function broughtBack({
    name,
    folder,
  }: DueBuild,): Promise<{
    readonly path: string;
    readonly text: string;
  }> {
    return {
      path: join(
        repository,
        folder,
        CHECKSUM_FILE_IN_BUILD,
      ),
      text: await readFile(
        join(
          checkout,
          `${name}.xml`,
        ),
        'utf8',
      ),
    };
  },),);
  await Promise.all(written.map(async function place({
    path,
    text,
  }: {
    readonly path: string;
    readonly text: string;
  },): Promise<void> {
    await writeFile(
      path,
      text,
    );
  },),);
}
