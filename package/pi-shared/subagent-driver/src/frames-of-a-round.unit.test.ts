/**
 The three frames a round's brief is written in, and the command that writes a prompt and its batch entry out of one.

 Every frame is read from the package's own text, which is the session's words as it wrote them on 2026-12-02, and the prompts are
 written into a folder of the test's own under its temporary folder, with a home of its own. Nothing here starts a run.

 @module
 */

import { execFile, } from 'node:child_process';
import {
  mkdir,
  mkdtemp,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { delimiter, dirname, join, } from 'node:path';
import { promisify, } from 'node:util';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  EVERY_SCRIPT_AND_SEARCH_IS_BOUNDED,
  NO_SYNTHETIC_HOST_LOAD,
  PLAIN_GIT_SENTENCE,
  ROUND_FRAME_NAMES,
  RoundFrameError,
  frameTextOf,
  isRoundFrameName,
  promptFromFrame,
  scratchOfARound,
  sentencesMissingFrom,
  wordCountOf,
  worktreeOfARound,
} from '../dist/final/node/index.mjs';

/**
 The first words of the paragraph every frame carries about the cgroup one build, lint, test or container gets.
 */
const SCOPED_COMMAND_PARAGRAPH_START = 'Run each build, lint, test and container';

/**
 The paragraph every frame carries about that cgroup, word for word: the one sentence of a brief that bounds a command the
 round's own agent starts.

 A scope is a control group beside the run's unit, so the unit's own swap cap does not reach it and a script that ran away inside
 one would page this machine out with nothing bounding it. This paragraph is what caps that swap, which is why the test below
 holds every frame to it word for word rather than to any part of it.
 */
const SCOPED_COMMAND_PARAGRAPH = 'Run each build, lint, test and container in its own `systemd-run --user --scope '
  + '--slice=agent-work.slice` with `MemoryMax`, `MemorySwapMax` set to the same value as `MemoryMax`, `CPUQuota`, `TasksMax`, '
  + '`IOWeight=1` and `RuntimeMaxSec`.';

/**
 Specialized promisified `execFile`, typed through Node's own adapter contract.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;
const execFileAsync = promisifyExecFile(execFile,);

/**
 A folder a test throws away, holding the runs folder, the two files a prompt is written from, and a `.git` folder so the command
 reads the folder as a checkout.
 */
async function makeFolder(): Promise<{
  readonly path: string;
  readonly runs: string;
  readonly body: string;
  readonly report: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>
}> {
  /**
   The folder.
   */
  const path = await mkdtemp(join(scratchRoot(), 'pi-round-frames-',),);
  /**
   The runs folder, its prompts and its batch lists live in.
   */
  const runs = join(path, 'runs',);
  await mkdir(runs, { recursive: true, },);
  await mkdir(join(path, '.git',), { recursive: true, },);
  /**
   The file holding the round's own sections.
   */
  const body = join(path, 'body.md',);
  await writeFile(body, '## What this is\n\nRound E9 of a plan, and the files it names.\n',);
  /**
   The file holding the round's own report items.
   */
  const report = join(path, 'report.md',);
  await writeFile(report, 'what stood on `main`, with file and line; and what you did not run, and why.\n',);
  return {
    path,
    runs,
    body,
    report,
    async [Symbol.asyncDispose]() {
      await rm(path, { recursive: true, force: true, },);
    },
  };
}

/**
 Runs the command that writes a prompt and its batch entry.

 @param request - the folder whose runs folder it writes into, and the words it is given

 @returns the status and both streams

 @example
 ```ts
 const ran = await runTheCommand({ folder, words: ['--frame=read-only-round'], });
 ```
 */
async function runTheCommand({
  folder,
  words,
}: {
  readonly folder: {
    readonly path: string;
    readonly runs: string;
  };
  readonly words: readonly string[];
}): Promise<{
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
}> {
  try {
    /**
     What the command printed.
     */
    const done = await execFileAsync(process.execPath, [
      new URL('write-a-prompt-and-its-batch-entry-from-a-frame.ts', import.meta.url,).pathname,
      ...words,
    ], {
      cwd: folder.path,
      env: {
        PATH: [dirname(process.execPath,), '/usr/bin',].join(delimiter,),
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

/**
 The words a prompt is written from, for one frame.

 @param folder - the folder the body and the report files are in

 @param frame - the frame

 @returns the command's words

 @example
 ```ts
 const words = wordsFor({ folder, frame: 'read-only-round' },);
 ```
 */
function wordsFor({
  folder,
  frame,
}: {
  readonly folder: {
    readonly runs: string;
    readonly body: string;
    readonly report: string;
  };
  readonly frame: string;
}): readonly string[] {
  return [
    `--frame=${frame}`,
    '--title=Routing: eleven open issues, each sized by what a run met',
    '--name=routing-eleven-open-issues',
    '--branch=docs/routing-eleven-open-issues',
    `--body=${folder.body}`,
    `--report=${folder.report}`,
    `--runs-folder=${folder.runs}`,
  ];
}

await describe({
  name: '',
  children: [
    describe({
      name: isRoundFrameName.name,
      children: [
        ...ROUND_FRAME_NAMES.map(function namesOne(frame,) {
          return it({
            name: `reads ${frame} as a frame this package ships`,
            fn: async () => {
              expect(isRoundFrameName(frame,),).toBe(true,);
            },
          },);
        },),
        it({
          name: 'refuses a name that is no frame of this package',
          fn: async () => {
            expect(isRoundFrameName('a-round-of-some-other-kind',),).toBe(false,);
            expect(() => frameTextOf({ frame: 'a-round-of-some-other-kind', },),).toThrow(RoundFrameError,);
            expect(() => frameTextOf({ frame: 'a-round-of-some-other-kind', },),).toThrow(ROUND_FRAME_NAMES.join(', ',),);
          },
        },),
      ],
    },),
    describe({
      name: 'the paragraph every frame carries about a command\'s own cgroup',
      children: ROUND_FRAME_NAMES.map(function namesItIn(frame,) {
        return it({
          name: `names MemorySwapMax at the MemoryMax value, from ${frame}`,
          fn: async () => {
            /**
             Every line of the frame that opens the paragraph.
             */
            const opening = frameTextOf({ frame, },)
              .split('\n',)
              .filter(function isTheParagraph(line,) {
                return line.startsWith(SCOPED_COMMAND_PARAGRAPH_START,);
              },);
            // One line, so a frame cannot carry a second paragraph a round would have to tell from this one.
            expect(opening,).toHaveLength(1,);
            expect(opening[0],).toBe(SCOPED_COMMAND_PARAGRAPH,);
          },
        },);
      },),
    },),
    describe({
      name: 'the linter line every frame carries',
      children: [
        it({
          name: 'names only the chromapm exposure folder in every frame',
          fn: async () => {
            // The retired folder name is assembled here so the live repository holds no such line.
            const retired: string = `@CHECKOUT@/.cache/${['toolchain', 'bin',].join('-',)}`;
            for (const frame of ROUND_FRAME_NAMES) {
              const text = frameTextOf({ frame, },);
              expect(text,).toContain(
                'run the repository\'s linter from your worktree\'s root on every file you changed (`@CHECKOUT@/.cache/chromapm-bin/monochromatic-lint <path>`)',
              );
              expect(text,).not.toContain(retired,);
            }
          },
        },),
      ],
    },),
    describe({
      name: 'a prompt written from each frame',
      children: [
        ...ROUND_FRAME_NAMES.map(function writesOne(frame,) {
          return it({
            name: `carries the ban on synthetic host load, the bounded-scripts sentence, the plain-git sentence and the scratch-folder lines, from ${frame}`,
            fn: async () => {
              /**
               The prompt the frame writes.
               */
              const prompt = promptFromFrame({
                frame,
                title: 'Routing: eleven open issues',
                name: 'routing-eleven-open-issues',
                branch: 'docs/routing-eleven-open-issues',
                body: '## What this is\n\nEleven issues, each sized.\n\n## Your list\n\n- #6425\n',
                report: 'the count of issues by verdict; and what you did not run, and why.',
                checkoutFolder: '/a-checkout-of-the-test',
                home: '/a-home-of-the-test',
              },);
              /**
               The scratch folder the frame names.
               */
              const scratch = scratchOfARound({
                home: '/a-home-of-the-test',
                name: 'routing-eleven-open-issues',
              },);
              expect(prompt,).toContain(NO_SYNTHETIC_HOST_LOAD,);
              expect(prompt,).toContain(EVERY_SCRIPT_AND_SEARCH_IS_BOUNDED,);
              expect(prompt,).toContain(PLAIN_GIT_SENTENCE,);
              expect(prompt,).toContain(`the run's scratch folder is \`${scratch}/\``,);
              expect(prompt,).toContain('is deleted a day after its last change',);
              expect(prompt,).toContain(worktreeOfARound({
                checkoutFolder: '/a-checkout-of-the-test',
                name: 'routing-eleven-open-issues',
              },),);
              expect(prompt,).toContain(`\`${scratch}/keep/report.md\``,);
              // Nothing of the frame's own placeholders is left for a run to read as its task.
              expect(prompt,).not.toContain('@',);
            },
          },);
        },),
        it({
          name: 'puts the round\'s own sections after the rules file and its own report items after the rules of a round',
          fn: async () => {
            /**
             The prompt the frame writes.
             */
            const prompt = promptFromFrame({
              frame: 'read-only-round',
              title: 'T',
              name: 'n',
              branch: 'docs/n',
              body: '## What this is\n\nRead this.\n',
              report: 'what you read, and why.',
              checkoutFolder: '/c',
              home: '/h',
            },);
            expect(prompt.indexOf('## What this is',),).toBeGreaterThan(prompt.indexOf('First read',),);
            expect(prompt.indexOf('## This workstation is not yours to change',),).toBeGreaterThan(prompt.indexOf('## What this is',),);
            expect(prompt.indexOf('what you read, and why.',),).toBeGreaterThan(prompt.indexOf('## Rules of this round',),);
            expect(prompt.indexOf('Write the same report to',),).toBeGreaterThan(prompt.indexOf('what you read, and why.',),);
            expect(prompt.startsWith('# T\n',),).toBe(true,);
          },
        },),
        it({
          name: 'keeps a read-only round off every machine, and says nothing of a machine to a round that needs none',
          fn: async () => {
            /**
             The three prompts one name writes.
             */
            const written = ROUND_FRAME_NAMES.map(function promptOf(frame,) {
              return promptFromFrame({
                frame,
                title: 'T',
                name: 'n',
                branch: 'docs/n',
                body: '## What this is\n\nRead this.\n',
                report: 'what you read.',
                checkoutFolder: '/c',
                home: '/h',
              },);
            },);
            expect(ROUND_FRAME_NAMES.indexOf('read-only-round',),).toBe(1,);
            expect(written[1],).toContain('Start no guest and no machine, on any backend, and run no `virsh` that changes anything.',);
            expect(written[0],).not.toContain('Start no guest and no machine',);
            expect(written[2],).not.toContain('Start no guest and no machine',);
          },
        },),
      ],
    },),
    describe({
      name: sentencesMissingFrom.name,
      children: [
        it({
          name: 'names each sentence a prompt lacks, and none when it carries them all',
          fn: async () => {
            /**
             The scratch folder the sentences are asked about.
             */
            const scratch = '/fixture/homedir/temp/agent/a-scratch';
            /**
             A prompt that carries every sentence.
             */
            const whole = [
              NO_SYNTHETIC_HOST_LOAD,
              EVERY_SCRIPT_AND_SEARCH_IS_BOUNDED,
              PLAIN_GIT_SENTENCE,
              `the run's scratch folder is \`${scratch}/\``,
              'is deleted a day after its last change',
            ].join('\n',);
            expect(sentencesMissingFrom({ prompt: whole, scratchFolder: scratch, },),).toEqual([],);
            expect(sentencesMissingFrom({ prompt: '', scratchFolder: scratch, },),).toHaveLength(5,);
            expect(sentencesMissingFrom({ prompt: whole.replace(PLAIN_GIT_SENTENCE, '',), scratchFolder: scratch, },),).toEqual([
              'the rule that Git is run as the plain word',
            ],);
          },
        },),
      ],
    },),
    describe({
      name: 'write-a-prompt-and-its-batch-entry-from-a-frame',
      children: [
        it({
          name: 'writes the prompt and a batch of one entry that names it, and says where both went',
          fn: async () => {
            await using folder = await makeFolder();
            /**
             What the command printed.
             */
            const ran = await runTheCommand({
              folder,
              words: [
                ...wordsFor({
                  folder,
                  frame: 'read-only-round',
                },),
                `--batch-file=${join(folder.runs, 'batch-of-2026-12-02-routing-eleven-open-issues.json',)}`,
              ],
            },);
            expect(ran.status,).toBe(0,);
            /**
             The prompt as it was written.
             */
            const prompt = await readFile(join(folder.runs, 'routing-eleven-open-issues-prompt.md',), 'utf8',);
            expect(prompt,).toContain('# Routing: eleven open issues, each sized by what a run met',);
            expect(prompt,).toContain('branch `docs/routing-eleven-open-issues`',);
            expect(prompt,).toContain(NO_SYNTHETIC_HOST_LOAD,);
            /**
             The batch list as it was written.
             */
            const batch: unknown = JSON.parse(await readFile(join(folder.runs, 'batch-of-2026-12-02-routing-eleven-open-issues.json',), 'utf8',),);
            expect(batch,).toEqual([{
              name: 'routing-eleven-open-issues',
              branch: 'docs/routing-eleven-open-issues',
              prompt: 'routing-eleven-open-issues-prompt.md',
              provider: 'rate-limit-fallback',
              model: 'writer',
            },],);
            expect(ran.stdout.trim(),).toBe(`wrote ${join(folder.runs, 'routing-eleven-open-issues-prompt.md',)} (${String(wordCountOf(prompt,),)} words) and ${join(folder.runs, 'batch-of-2026-12-02-routing-eleven-open-issues.json',)}, a batch of one entry`,);
          },
        },),
        it({
          name: 'makes the runs folder of a computer that has started no run yet',
          fn: async () => {
            await using folder = await makeFolder();
            /**
             A runs folder nothing has made.
             */
            const runs = join(folder.path, 'no-runs-yet',);
            /**
             What the command printed.
             */
            const ran = await runTheCommand({
              folder,
              words: [
                ...wordsFor({
                  folder: { ...folder, runs, },
                  frame: 'read-only-round',
                },),
                `--batch-file=${join(runs, 'batch.json',)}`,
              ],
            },);
            expect(ran.stderr,).toBe('',);
            expect(ran.status,).toBe(0,);
            expect(await readFile(join(runs, 'routing-eleven-open-issues-prompt.md',), 'utf8',),).toContain('# Routing: eleven open issues',);
            expect(await readFile(join(runs, 'batch.json',), 'utf8',),).toContain('routing-eleven-open-issues-prompt.md',);
          },
        },),
        it({
          name: 'names the limits the caller gave in the entry, and no limit the caller left out',
          fn: async () => {
            await using folder = await makeFolder();
            await runTheCommand({
              folder,
              words: [
                ...wordsFor({
                  folder,
                  frame: 'round-on-a-package-of-this-repository',
                },),
                '--cpu-percent=200',
                '--memory=8G',
                '--tasks=3000',
                '--wall=28200',
                `--batch-file=${join(folder.runs, 'batch.json',)}`,
              ],
            },);
            expect(
              JSON.parse(await readFile(join(folder.runs, 'batch.json',), 'utf8',),),
            ).toEqual([{
              name: 'routing-eleven-open-issues',
              branch: 'docs/routing-eleven-open-issues',
              prompt: 'routing-eleven-open-issues-prompt.md',
              provider: 'rate-limit-fallback',
              model: 'writer',
              cpuPercent: 200,
              tasks: 3_000,
              wall: 28_200,
              memory: '8G',
            },],);
          },
        },),
        it({
          name: 'refuses a frame this package has none of, and writes nothing',
          fn: async () => {
            await using folder = await makeFolder();
            /**
             What the command answered.
             */
            const ran = await runTheCommand({
              folder,
              words: wordsFor({
                folder,
                frame: 'a-round-of-some-other-kind',
              },),
            },);
            expect(ran.status,).not.toBe(0,);
            expect(ran.stderr,).toContain('--frame names no frame this package has',);
            expect(ran.stderr,).toContain('read-only-round',);
          },
        },),
        it({
          name: 'refuses a line that names no title, no name, no branch, no body or no report',
          fn: async () => {
            await using folder = await makeFolder();
            /* oxlint-disable eslint/no-await-in-loop -- one refused line after another, each its own process, which is what a
               test of five refusals is. See doc/lint/sequential-awaits.md. */
            for (const missing of ['--title=', '--name=', '--branch=', '--body=', '--report=',]) {
              /**
               What the command answered with that option left out.
               */
              const ran = await runTheCommand({
                folder,
                words: wordsFor({
                  folder,
                  frame: 'read-only-round',
                },).filter(function isNotThisOption(word,) {
                  return !word.startsWith(missing,);
                },),
              },);
              expect(ran.status,).not.toBe(0,);
              expect(ran.stderr,).toContain(`${missing.slice(0, -1,)} is required`,);
            }
            /* oxlint-enable eslint/no-await-in-loop */
          },
        },),
      ],
    },),
  ],
},);
