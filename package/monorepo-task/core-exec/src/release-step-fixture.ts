/**
 A disposable runner for the tests of the release step programs (`music-player-release-detect.ts`,
 `music-player-release-plan.ts`, `music-player-release-checksums.ts`, `music-player-release-attached-files.ts` and
 `detect-release-from-cargo-version.ts`): a working folder, the runner files a step appends to, and a stand-in `git`
 that answers from a script.

 The stand-in `git` is a stand-in: it prints what this fixture was told to print and records the argument vector it was
 called with, so a test can check which commands the plan step runs without a repository. Nothing here claims to be what
 real `git` prints; the commands themselves are the ones a real run used, which the step's own log names.

 No command of this fixture reaches the network, this machine's session bus or the developer's own tools: the environment
 is built from scratch for each run (so `DBUS_SESSION_BUS_ADDRESS` is not inherited), `HOME` is a folder under the
 fixture, and `PATH` holds the stand-ins, `/usr/bin` and `/bin` only.

 @module
 */

import {
  mkdir,
  mkdtemp,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';

import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  collect,
  readIfPresent,
  writeScript,
} from './github-actions-step-fixture-process.ts';

//region The stand-in git

/**
 Program name the plan step runs its Git commands with.
 */
const GIT_PROGRAM = 'git';

/**
 Environment variable that names the file the stand-in `git` keeps its answers in.
 */
export const GIT_ANSWERS_VARIABLE = 'GIT_STAND_IN_ANSWERS';

/**
 Environment variable that names the file the stand-in `git` records its calls in.
 */
export const GIT_RECORDS_VARIABLE = 'GIT_STAND_IN_RECORDS';

/**
 Source of the stand-in `git`, which is a stand-in: it answers printed output this fixture was told to give, never a
 repository's.
 */
const STAND_IN_GIT_SOURCE = `
import { appendFileSync, readFileSync } from 'node:fs';

const answers = JSON.parse(readFileSync(process.env.${GIT_ANSWERS_VARIABLE}, 'utf8'));
const argv = process.argv.slice(2);
appendFileSync(process.env.${GIT_RECORDS_VARIABLE}, \`\${JSON.stringify(argv)}\\n\`);
const command = argv[0];
const statusOf = (name) => (typeof answers[name] === 'number' ? answers[name] : 0);
if (command === 'cat-file') {
  const requested = argv[2] ?? '';
  if (requested.endsWith('^{commit}')) {
    process.exit(typeof answers.catFileCommit === 'number' ? answers.catFileCommit : statusOf('catFile'));
  }
  if (requested.includes(':') && typeof answers.catFileManifest === 'number') process.exit(answers.catFileManifest);
  process.exit(statusOf('catFile'));
}
if (command === 'show') {
  if (statusOf('showStatus') !== 0) {
    process.stderr.write('stand-in git: the manifest could not be read\\n');
    process.exit(statusOf('showStatus'));
  }
  process.stdout.write(answers.show ?? '');
  process.exit(0);
}
if (command === 'ls-remote') {
  if (statusOf('lsRemoteStatus') !== 0) process.exit(statusOf('lsRemoteStatus'));
  const ref = argv[3] ?? '';
  const byTag = answers.lsRemoteByTag ?? {};
  process.stdout.write(typeof byTag[ref] === 'string' ? byTag[ref] : (answers.lsRemote ?? ''));
  process.exit(0);
}
if (command === 'fetch') {
  if (statusOf('fetch') !== 0) process.stderr.write('stand-in git: the fetch was refused\\n');
  process.exit(statusOf('fetch'));
}
if (command === 'diff') {
  if (statusOf('diff') !== 0) {
    process.stderr.write('stand-in git: the comparison was refused\\n');
    process.exit(statusOf('diff'));
  }
  process.stdout.write((answers.changed ?? []).map((path) => \`\${path}\\0\`).join(''));
  process.exit(0);
}
process.stderr.write(\`stand-in git: no answer for \${command}\\n\`);
process.exit(1);
`;

/**
 What the stand-in `git` answers.
 */
export type GitAnswers = {
  /**
   Status of `cat-file -e`, which says whether the event's `before` commit is in the checkout; absent means 0.
   */
  readonly catFile?: number;
  /**
   Status of a `cat-file -e` question about the event's `before` commit, which overrides `catFile` when present.
   */
  readonly catFileCommit?: number;
  /**
   Status of a `cat-file -e` question about a file in the `before` commit, which overrides `catFile` when present.
   */
  readonly catFileManifest?: number;
  /**
   Status of `fetch`, which says whether the commit or `main` could be fetched; absent means 0.
   */
  readonly fetch?: number;
  /**
   Text of the manifest `show` prints for the `before` commit; absent means no text.
   */
  readonly show?: string;
  /**
   Status of `show`; absent means 0.
   */
  readonly showStatus?: number;
  /**
   Text `ls-remote --tags` prints, which holds the tag line when the tag exists; absent means nothing.
   */
  readonly lsRemote?: string;
  /**
   Per-ref answers of `ls-remote --tags`, keyed by the full `refs/tags/...` argument; a ref absent here uses `lsRemote`.
   */
  readonly lsRemoteByTag?: Readonly<Record<string, string>>;
  /**
   Status of `ls-remote`; absent means 0.
   */
  readonly lsRemoteStatus?: number;
  /**
   Status of `diff`, which says whether the comparison could be made; absent means 0.
   */
  readonly diff?: number;
  /**
   Paths the comparison reports, which the step reads as the branch's change; absent means no change.
   */
  readonly changed?: readonly string[];
};

//endregion The stand-in git

//region The runner

/**
 What one program run left behind.
 */
export type ReleaseStepRun = {
  /**
   Exit status of the program.
   */
  readonly status: number;
  /**
   Standard output.
   */
  readonly stdout: string;
  /**
   Standard error.
   */
  readonly stderr: string;
  /**
   The outputs the step appended, one entry per name; a repeated name keeps its last value.
   */
  readonly outputs: Readonly<Record<string, string>>;
  /**
   What the step appended to the run's summary page.
   */
  readonly summary: string;
  /**
   Every `git` argument vector the stand-in was called with, in order.
   */
  readonly gitCalls: readonly (readonly string[])[];
};

/**
 A disposable runner for one test.
 */
export type ReleaseStepFixture = {
  /**
   The working folder the program runs in, which stands for the checkout.
   */
  readonly work: string;
  /**
   Folder that comes first on `PATH` and holds the stand-in `git`.
   */
  readonly programs: string;
  /**
   Sets what the stand-in `git` answers.
   */
  readonly answerGit: (answers: GitAnswers,) => Promise<void>;
  /**
   Writes a file into the working folder, creating the folders it needs.
   */
  readonly writeFile: (request: {
    readonly path: string;
    readonly text: string
  },) => Promise<void>;
  /**
   Runs a program with the runner's environment and returns what it left.
   */
  readonly run: (request: {
    readonly program: string;
    readonly env: Readonly<Record<string, string>>
  },) => Promise<ReleaseStepRun>;
  /**
   The environment a program run gets, for a test that starts a stand-in program of its own with it.
   */
  readonly environmentOf: (env: Readonly<Record<string, string>>,) => Readonly<Record<string, string>>;
  /**
   Removes the fixture when a `await using` scope ends.
   */
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Whether a parsed record is a `git` argument vector: an array of strings.

 @param value - What `JSON.parse` gave

 @returns true when every entry is a string

 @example
 ```ts
 const ok = isWordList(['fetch', '--no-tags',],);
 ```
 */
function isWordList(value: unknown,): value is readonly string[] {
  return Array.isArray(value,)
    && value.every(function isWord(entry: unknown,): boolean {
      return ((typeof entry) === 'string');
    },);
}

/**
 Reads the outputs a step appended, which is one `name=value` per line.

 @param text - The whole `GITHUB_OUTPUT` file

 @returns one entry per name

 @example
 ```ts
 const outputs = outputsOf('android=true\n',);
 ```
 */
function outputsOf(text: string,): Readonly<Record<string, string>> {
  /**
   One entry per line that holds a name.
   */
  const entries = text.split('\n',)
    .filter(function notEmpty(line: string,): boolean {
      return line.includes('=',);
    },)
    .map(function split(line: string,): readonly [
      string,
      string
    ] {
      /**
       Where the name ends, which is the first `=` of the line.
       */
      const at = line.indexOf('=',);
      return [
        line.slice(
          0,
          at,
        ),
        line.slice(at + 1,),
      ];
    },);
  return Object.fromEntries(entries,);
}

/**
 Makes a disposable runner with the stand-in `git` ready.

 @returns the runner

 @example
 ```ts
 await using fixture = await createReleaseStepFixture();
 ```
 */
export async function createReleaseStepFixture(): Promise<ReleaseStepFixture> {
  /**
   Everything of this fixture lives under one disposable folder outside every checkout.
   */
  const root = await mkdtemp(join(
    scratchRoot(),
    'music-player-release-step-',
  ),);
  /**
   The working folder the program runs in.
   */
  const work = join(
    root,
    'checkout',
  );
  /**
   The stand-in programs and, first among them, `git`.
   */
  const programs = join(
    root,
    'programs',
  );
  /**
   The fixture's own home folder, so no tool of the run reads the developer's.
   */
  const home = join(
    root,
    'home',
  );
  /**
   The fixture's own runtime folder.
   */
  const runtime = join(
    root,
    'runtime',
  );
  await Promise.all([
    work,
    programs,
    home,
    runtime,
  ].map(async function make(folder: string,) {
    await mkdir(
      folder,
      { recursive: true, },
    );
  },),);
  /**
   The file the stand-in `git` answers from.
   */
  const answersFile = join(
    root,
    'git-answers.json',
  );
  /**
   The file the stand-in `git` records its calls in.
   */
  const recordsFile = join(
    root,
    'git-calls.jsonl',
  );
  await writeFile(
    answersFile,
    JSON.stringify({},),
  );
  await writeFile(
    recordsFile,
    '',
  );
  await writeScript({
    path: join(
      programs,
      GIT_PROGRAM,
    ),
    source: STAND_IN_GIT_SOURCE,
  },);
  /**
   The runner files a step appends to.
   */
  const runnerFiles = {
    output: join(
      root,
      'github-output',
    ),
    summary: join(
      root,
      'github-step-summary',
    ),
  };
  /**
   Builds the child's whole environment from nothing, so nothing of the developer's is inherited.

   @param env - The step's own variables, which win over the runner's

   @returns The environment of one run

   @example
   ```ts
   const env = environmentOf({ REF: MAIN_REF, },);
   ```
   */
  function environmentOf(
    env: Readonly<Record<string, string>>,
  ): Readonly<Record<string, string>> {
    return {
      PATH: `${programs}:/usr/bin:/bin`,
      HOME: home,
      XDG_RUNTIME_DIR: runtime,
      GITHUB_OUTPUT: runnerFiles.output,
      GITHUB_STEP_SUMMARY: runnerFiles.summary,
      [GIT_ANSWERS_VARIABLE]: answersFile,
      [GIT_RECORDS_VARIABLE]: recordsFile,
      ...env,
    };
  }
  return {
    work,
    programs,
    async answerGit(answers: GitAnswers,): Promise<void> {
      await writeFile(
        answersFile,
        JSON.stringify(answers,),
      );
    },
    async writeFile({
      path,
      text,
    }: {
      readonly path: string;
      readonly text: string;
    },): Promise<void> {
      /**
       The file's whole path, under the working folder.
       */
      const full = join(
        work,
        path,
      );
      await mkdir(
        dirname(full,),
        { recursive: true, },
      );
      await writeFile(
        full,
        text,
      );
    },
    async run({
      program,
      env,
    }: {
      readonly program: string;
      readonly env: Readonly<Record<string, string>>;
    },): Promise<ReleaseStepRun> {
      await Promise.all(Object.values(runnerFiles,)
        .map(async function empty(file: string,) {
          await writeFile(
            file,
            '',
          );
        },),);
      await writeFile(
        recordsFile,
        '',
      );
      /**
       The child's whole environment, built from nothing so nothing of the developer's is inherited.
       */
      const environment = environmentOf(env,);
      /**
       What the program printed and its status.
       */
      const result = await collect({
        command: [
          process.execPath,
          program,
        ],
        env: environment,
        cwd: work,
      },);
      return {
        ...result,
        outputs: outputsOf(await readIfPresent(runnerFiles.output,),),
        summary: await readIfPresent(runnerFiles.summary,),
        gitCalls: (await readIfPresent(recordsFile,)).split('\n',)
          .filter(function hasCall(line: string,): boolean {
            return line !== '';
          },)
          .map(function parse(line: string,): readonly string[] {
            /**
             The record the stand-in `git` wrote, which this test's own program shapes.
             */
            const parsed: unknown = JSON.parse(line,);
            if (!isWordList(parsed,))
              throw new Error(`A stand-in git record is not an argument vector: ${line}`,);
            return parsed;
          },),
      };
    },
    environmentOf,
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(
        root,
        {
          recursive: true,
          force: true,
        },
      );
    },
  };
}

//endregion The runner

/**
 Reads a file of the fixture, for a test that checks what a step wrote.

 @param path - Whole path

 @returns the file's text

 @example
 ```ts
 const sums = await readFixtureFile(join(fixture.work, 'checksums', 'SHA256SUMS'),);
 ```
 */
export async function readFixtureFile(path: string,): Promise<string> {
  return await readFile(
    path,
    'utf8',
  );
}
