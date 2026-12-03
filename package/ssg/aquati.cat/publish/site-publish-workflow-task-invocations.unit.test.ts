/**
 The site-publish workflow against the tasks it calls.

 The workflow (`.github/workflows/site-publish.yml`) and this package's publish tasks were written by two separate
 rounds against one design, and nothing compared them: the `aws` job ran `publish:aws -- --build <id>` while that
 task refuses to run without `--bucket` and `--release-assets`, the artifact carrying the build was uploaded from a
 folder the build never writes, and the sweep's report was uploaded from a folder the sweep never writes. Each of
 those stops the first real publish, which is the owner's, so this suite makes the comparison instead: it reads the
 workflow and asserts, call by call, the options the called task requires and the files it reads.

 Where a requirement can be read from the task's own code it is read from there rather than restated here, so a task
 that gains a required option reddens this suite. `publish:aws` goes further: its own parser is imported from the
 built artifact and run, which is what proves the reading below finds exactly what that parser enforces.

 The task definitions are read from the package's own `task.ts`, which is the file `task-run` loads
 (`package/monorepo-task/cli/src/load.ts`, `loadPackageTasks`), so this suite reads the artifact CI runs and not a
 copy of it.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { readFile, } from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path/posix';
import { fileURLToPath, } from 'node:url';

import {
  UsageError,
  awsPublishOptions,
} from '../dist/final/node/index.mjs';

//region Where the two sides live

/**
 The folder of the package this suite belongs to, which every path in the task sources is written against.
 */
const PACKAGE_FOLDER = fileURLToPath(new URL('../', import.meta.url),);

/**
 The repository root, four folders above this suite.
 */
const REPOSITORY_FOLDER = fileURLToPath(new URL('../../../../', import.meta.url),);

/**
 The built tree every publish task reads, as this repository spells it.

 Each publish task resolves `dist` against the package folder (`publish/manifest-task.ts` `DEFAULT_DIST_DIR`,
 `publish/aws-task.ts` `PACKAGE_ROOT`), and `task-run` runs a package task with the package as its working
 directory, so a tree one job hands another has this path on both sides.
 */
const SITE_TREE = join(
  'package',
  'ssg',
  'aquati.cat',
  'dist',
);

/**
 The workflow this suite reads.
 */
const WORKFLOW_PATH = join(
  REPOSITORY_FOLDER,
  '.github',
  'workflows',
  'site-publish.yml',
);

/**
 The whole workflow, read once.
 */
const workflowText = await readFile(
  WORKFLOW_PATH,
  'utf8',
);

//endregion Where the two sides live

//region Reading a task's own option contract

/**
 One flag a task refuses to run without, and the source text that proves the refusal is still there.

 The text is matched, not the line number: a moved guard keeps this row alive, and a deleted one fails it.
 */
type GuardFlag = {
  readonly flag: string;
  readonly module: string;
  readonly text: string;
};

/**
 What one task the workflow calls needs from its caller.

 `optionsModule` is empty only for a task that reads no option at all.
 */
type TaskContract = {
  readonly task: string;
  readonly optionsModule: string;
  readonly accepts: 'spec-map' | 'flag-literals' | 'none';
  readonly requiredByRequireOption: readonly string[];
  readonly requiredByGuard: readonly GuardFlag[];
};

/**
 The contract of every task the workflow calls, read from the module that states it.

 A publish task states an option it refuses to run without through `requireOption`, and the options it accepts
 through its own spec map (`parseOptions`); the sweep states them as the flag words its reader looks for; the
 Caddy block suite reads no flag and takes one optional positional path.
 */
const TASK_CONTRACTS: readonly TaskContract[] = [
  {
    task: 'publish:manifest',
    optionsModule: 'publish/manifest-task.ts',
    accepts: 'spec-map',
    requiredByRequireOption: ['--build',],
    requiredByGuard: [],
  },
  {
    task: 'publish:verify',
    optionsModule: 'publish/verify-task.ts',
    accepts: 'spec-map',
    // `--base` is refused inside the assertions rather than at the parse, because `--only-content` runs without it.
    requiredByRequireOption: ['--build',],
    requiredByGuard: [
      {
        flag: '--base',
        module: 'publish/verify-remote.ts',
        text: 'no --base was given',
      },
    ],
  },
  {
    task: 'publish:aws',
    optionsModule: 'publish/aws-publish.ts',
    accepts: 'spec-map',
    requiredByRequireOption: [
      '--build',
      '--bucket',
      '--release-assets',
    ],
    requiredByGuard: [],
  },
  {
    task: 'publish:fastly',
    optionsModule: 'publish/fastly-task.ts',
    accepts: 'spec-map',
    requiredByRequireOption: ['--build',],
    requiredByGuard: [],
  },
  {
    task: 'test:sweep',
    optionsModule: 'sweep/read-the-sweep-command-line.ts',
    accepts: 'flag-literals',
    requiredByRequireOption: [],
    requiredByGuard: [
      {
        flag: '--dist',
        module: 'sweep/read-the-sweep-command-line.ts',
        text: '--dist names the built tree to sweep',
      },
    ],
  },
  {
    task: 'test:caddy-block',
    optionsModule: '',
    accepts: 'none',
    requiredByRequireOption: [],
    requiredByGuard: [],
  },
];

/**
 Reads one file of the package, by its path from the package folder.

 @param path - package-relative path of the file to read

 @returns the file's text
 */
async function packageModuleText(path: string,): Promise<string> {
  return await readFile(
    join(
      PACKAGE_FOLDER,
      path,
    ),
    'utf8',
  );
}

/**
 Reads the flags a module states through `requireOption`, which is how a task refuses to run without one.

 @param source - the module's text

 @returns the flags, in source order
 */
function requiredFlagsOf(source: string,): readonly string[] {
  return [...source.matchAll(/requireOption\(\{[\s\S]{0,300}?flag: '(--[a-z-]+)'/g,),].map(
    function flagOf(match,) {
      return match[1] ?? '';
    },
  );
}

/**
 Reads the flags a module's own `parseOptions` spec map declares, and what each takes.

 @param source - the module's text

 @returns the flags, in source order
 */
function specMapFlagsOf(source: string,): readonly string[] {
  return [...source.matchAll(/'(--[a-z-]+)',\s*'(?:value|repeat|switch)'/g,),].map(
    function flagOf(match,) {
      return match[1] ?? '';
    },
  );
}

/**
 Reads the flag words a module looks for on its command line.

 @param source - the module's text

 @returns the flags, in source order
 */
function lookedForFlagsOf(source: string,): readonly string[] {
  return [...source.matchAll(/flag: '(--[a-z-]+)'/g,),].map(function flagOf(match,) {
    return match[1] ?? '';
  });
}

/**
 Reads the flags one task accepts, from the place its own code states them.

 @param contract - the task whose module is read

 @returns the accepted flags, in the order the module states them
 */
async function acceptedFlagsOf(contract: TaskContract,): Promise<readonly string[]> {
  if (contract.accepts === 'none') return [];
  const source = await packageModuleText(contract.optionsModule,);
  return contract.accepts === 'spec-map' ? specMapFlagsOf(source,) : lookedForFlagsOf(source,);
}

//endregion Reading a task's own option contract

//region Reading the workflow

/**
 One step of the workflow, as its own lines.
 */
type WorkflowStep = {
  readonly job: string;
  readonly lines: readonly string[];
};

/**
 Splits the workflow into its steps, each keeping the job it belongs to.

 Only what this suite reads is parsed: a job is a two-space key under `jobs:`, and a step starts with a four-space
 `- ` line. A line inside a step body that starts with a dash is indented deeper and stays with its step.

 @param workflow - the workflow's text

 @returns every step, in file order
 */
function stepsOf({ workflow }: { readonly workflow: string; },): readonly WorkflowStep[] {
  /**
   Every step read so far.
   */
  const steps: WorkflowStep[] = [];
  /**
   The job the lines being read belong to.
   */
  let job = '';
  /**
   Whether the reader has passed the `jobs:` key.
   */
  let insideJobs = false;
  /**
   The lines of the step being read, or nothing between steps.
   */
  let current: string[] | undefined;
  for (const line of workflow.split('\n',)) {
    if (line === 'jobs:') {
      insideJobs = true;
      continue;
    }
    if (!insideJobs) continue;
    /**
     The job name this line opens, when it opens one.
     */
    const jobMatch = /^ {2}([a-z][a-z0-9-]*):$/.exec(line,);
    if (jobMatch !== null) {
      if (current !== undefined) steps.push({
        job,
        lines: current,
      },);
      current = undefined;
      job = jobMatch[1] ?? '';
      continue;
    }
    if (/^ {4}- /.test(line,)) {
      if (current !== undefined) steps.push({
        job,
        lines: current,
      },);
      current = [line,];
      continue;
    }
    if (current !== undefined) current.push(line,);
  }
  if (current !== undefined) steps.push({
    job,
    lines: current,
  },);
  return steps;
}

/**
 Removes the quotes YAML and the shell need, so a compared value is the value.

 @param value - a value as the workflow spells it

 @returns the value without one pair of surrounding quotes
 */
function unquoted(value: string,): string {
  if ((value.startsWith('"',) && value.endsWith('"',)) || (value.startsWith('\'',) && value.endsWith('\'',))) {
    return value.slice(
      1,
      -1,
    );
  }
  return value;
}

/**
 Reads the `with:` inputs of one step, joining a block scalar into its lines.

 @param step - the step to read

 @returns each input by name, or an empty map when the step has no `with:` block
 */
function withFieldsOf({ step }: { readonly step: WorkflowStep; },): ReadonlyMap<string, string> {
  /**
   Every input read so far.
   */
  const fields = new Map<string, string>();
  /**
   Where the `with:` block starts, or -1 when the step has none.
   */
  let index = step.lines.findIndex(function isWith(line,) {
    return /^ {6}with:$/.test(line,);
  },);
  if (index === -1) return fields;
  /**
   The input name a block scalar belongs to, while one is being read.
   */
  let blockName: string | undefined;
  /**
   The lines of that block scalar.
   */
  let blockLines: string[] = [];
  index += 1;
  for (; index < step.lines.length; index += 1) {
    /**
     The line being read.
     */
    const line = step.lines[index] ?? '';
    /**
     The input this line opens, when it opens one.
     */
    const fieldMatch = /^ {8}([a-z][a-z0-9-]*): ?(.*)$/.exec(line,);
    if (fieldMatch !== null) {
      if (blockName !== undefined) {
        fields.set(
          blockName,
          blockLines.join('\n',),
        );
        blockName = undefined;
        blockLines = [];
      }
      /**
       The input's name.
       */
      const name = fieldMatch[1] ?? '';
      /**
       The input's value, or the start of a block scalar.
       */
      const value = fieldMatch[2] ?? '';
      if (value === '|') blockName = name;
      else fields.set(
        name,
        unquoted(value,),
      );
      continue;
    }
    if (blockName !== undefined) {
      blockLines.push(line.trim(),);
      continue;
    }
    // A comment inside the block belongs to the block's own inputs, so it never ends the read.
    if ((line.trim() === '') || line.trim().startsWith('#',)) continue;
    if (!/^ {9}/.test(line,)) break;
  }
  if (blockName !== undefined) {
    fields.set(
      blockName,
      blockLines.join('\n',),
    );
  }
  return fields;
}

/**
 Reads the value of one step-level key, such as `uses`, `name` or `run`.

 A step's first key shares the line with its dash (`    - name: ...`) and every later one is indented six spaces, so
 both spellings are read here and the deeper keys of a `with:` or `run:` block are left to their own reader.

 @param step - the step to read

 @param key - the key whose line is read

 @returns the value, or undefined when the step has no such line
 */
function stepValueOf({
  step,
  key,
}: {
  readonly step: WorkflowStep;
  readonly key: string;
},): string | undefined {
  /**
   The two ways one step-level key is written.
   */
  const pattern = new RegExp(`^ {4}- ${key}: (.*)$|^ {6}${key}: (.*)$`, 'u',);
  for (const line of step.lines) {
    /**
     The value this line writes for the key, when it writes one.
     */
    const match = pattern.exec(line,);
    if (match !== null) return unquoted((match[1] ?? match[2] ?? '').trim(),);
  }
  return undefined;
}

/**
 One artifact a job uploads or downloads.
 */
type ArtifactMove = {
  readonly job: string;
  readonly action: 'upload' | 'download';
  readonly name: string;
  readonly path: string | undefined;
  readonly stepName: string;
};

/**
 Collects every artifact move of the workflow, in file order.

 @param steps - the workflow's steps

 @returns each move, in file order
 */
function artifactMovesOf({ steps }: { readonly steps: readonly WorkflowStep[]; },): readonly ArtifactMove[] {
  /**
   Every move read so far.
   */
  const moves: ArtifactMove[] = [];
  for (const step of steps) {
    /**
     The action the step runs, or undefined when it runs none.
     */
    const uses = stepValueOf({
      step,
      key: 'uses',
    },);
    if (uses === undefined) continue;
    /**
     Which artifact action this is, or undefined for any other action.
     */
    const action = uses.includes('upload-artifact',)
      ? 'upload'
      : (uses.includes('download-artifact',) ? 'download' : undefined);
    if (action === undefined) continue;
    /**
     The step's `with:` inputs.
     */
    const fields = withFieldsOf({ step, },);
    /**
     The artifact name this move names.
     */
    const name = fields.get('name',);
    if (name === undefined) continue;
    moves.push({
      job: step.job,
      action,
      name,
      path: fields.get('path',),
      stepName: stepValueOf({
        step,
        key: 'name',
      },) ?? '',
    },);
  }
  return moves;
}

/**
 One call of this package's task CLI, as the workflow writes it.
 */
type Invocation = {
  readonly job: string;
  readonly task: string;
  readonly words: readonly string[];
  readonly line: string;
};

/**
 Reads every `task-run //package/ssg/aquati.cat:<task> -- <words>` call in the workflow.

 @param steps - the workflow's steps

 @returns each call, in file order
 */
function invocationsOf({ steps }: { readonly steps: readonly WorkflowStep[]; },): readonly Invocation[] {
  /**
   Every call read so far.
   */
  const invocations: Invocation[] = [];
  /**
   The task CLI word, which every call of this package's tasks starts with.
   */
  const callPattern = /task-run \/\/package\/ssg\/aquati\.cat:([a-z0-9:._-]+)(.*)$/;
  for (const step of steps) {
    for (const line of step.lines) {
      /**
       The task name and the rest of the line, when this line is such a call.
       */
      const call = callPattern.exec(line,);
      if (call === null) continue;
      /**
       Everything written after the task name, which is the option words and their values.
       */
      const rest = (call[2] ?? '').trim();
      /**
       The words with the separating `--` removed.
       */
      const afterSeparator = rest.startsWith('--',) ? rest.slice(2,).trim() : rest;
      invocations.push({
        job: step.job,
        task: call[1] ?? '',
        words: afterSeparator === ''
          ? []
          : afterSeparator.split(/\s+/u,)
            .map(function withoutQuotes(word,) {
              return unquoted(word,);
            },),
        line: line.trim(),
      },);
    }
  }
  return invocations;
}

/**
 Reads the flags among a call's words.

 @param words - everything written after the task name

 @returns the flags, in written order
 */
function flagsAmong({ words }: { readonly words: readonly string[]; },): readonly string[] {
  return words.filter(function isFlag(word,) {
    return /^--[a-z][a-z-]*$/u.test(word,);
  },);
}

/**
 Reads the value written after one flag.

 @param words - everything written after the task name

 @param flag - the flag whose value is read

 @returns the word after the flag, or undefined when the flag is absent or last
 */
function valueOf({
  words,
  flag,
}: {
  readonly words: readonly string[];
  readonly flag: string;
},): string | undefined {
  /**
   Where the flag stands among the words, or -1 when it is absent.
   */
  const index = words.indexOf(flag,);
  return index === -1 ? undefined : words[index + 1];
}

/**
 The workflow, split into the pieces this suite compares.
 */
const steps = stepsOf({ workflow: workflowText, },);

/**
 Every call of this package's tasks the workflow makes.
 */
const invocations = invocationsOf({ steps, },);

/**
 Every artifact the workflow uploads or downloads.
 */
const artifactMoves = artifactMovesOf({ steps, },);

//endregion Reading the workflow

//region The contract rows are still the modules' own

await describe({
  name: '',
  children: [
    describe({
      name: 'the contract rows this suite compares against',
      children: [
        ...TASK_CONTRACTS.map(function rowTest(contract,) {
          return it({
            name: `${contract.task}: the module still states the flags this suite holds it to`,
            fn: async () => {
              if (contract.optionsModule === '') {
                expect(
                  contract.requiredByRequireOption,
                  `${contract.task} reads no option, so it can hold no required flag`,
                ).toHaveLength(0,);
                return;
              }
              /**
               The module's own text.
               */
              const source = await packageModuleText(contract.optionsModule,);
              // Read rather than listed here, so a task that gains a required option reddens this suite instead of
              // failing on the first real publish.
              expect(
                requiredFlagsOf(source,),
                `${contract.optionsModule} states through requireOption`,
              ).toEqual(contract.requiredByRequireOption,);
              for (const guard of contract.requiredByGuard) {
                /**
                 The text of the module the guard is written into.
                 */
                const guarded = await packageModuleText(guard.module,);
                expect(
                  guarded,
                  `${guard.module} must still refuse to run without ${guard.flag}`,
                ).toContain(guard.text,);
              }
            },
          },);
        },),
        it({
          name: 'publish:aws: the flags read from its source are the flags its own parser enforces',
          fn: async () => {
            /**
             A build id of the shape the version job stamps, which the parser does not read past.
             */
            const build = '2026.12.03.041500-4f3a1b2c9d0e';
            /**
             Every required flag with a value, as the workflow writes them.
             */
            const requiredValues = [
              ['--build', build,],
              ['--bucket', 'a-test-bucket',],
              ['--release-assets', 'release-assets',],
            ] as const;
            /**
             The words of a complete call.
             */
            const complete = requiredValues.flatMap(function pairOf([flag, value,],) {
              return [flag, value,];
            },);
            // The control this suite rests on: the parser accepts a complete call, so a refusal below is about the
            // flag that was left out and not about the call's shape.
            expect(function parseComplete() {
              awsPublishOptions({ argv: complete, },);
            },).not.toThrow();
            const contract = TASK_CONTRACTS.find(function isAws(candidate,) {
              return candidate.task === 'publish:aws';
            },);
            expect(contract,).toBeDefined();
            expect(requiredFlagsOf(await packageModuleText('publish/aws-publish.ts',),),).toEqual(
              requiredValues.map(function flagOf([flag,],) {
                return flag;
              },),
            );
            for (const [flag, value,] of requiredValues) {
              /**
               The same call with this one flag and its value left out.
               */
              const without = complete.filter(function isNotThis(word,) {
                return (word !== flag) && (word !== value);
              },);
              /**
               What the parser threw, or undefined when it accepted the call.
               */
              let caught: unknown;
              try {
                awsPublishOptions({ argv: without, },);
              }
              catch (error) {
                caught = error;
              }
              expect(caught, `publish:aws must refuse a call without ${flag}`,).toBeInstanceOf(
                UsageError,
              );
              expect((caught as Error).message,).toContain(flag,);
            }
          },
        },),
      ],
    },),
    //endregion The contract rows are still the modules' own

    //region The workflow's calls

    describe({
      name: 'the workflow calls this package\'s tasks',
      children: [
        it({
          name: 'naming tasks the package declares, so task-run can start every one',
          fn: async () => {
            /**
             The package's own task file, which is the artifact `task-run` loads.
             */
            const taskFile: unknown = await import(
              new URL('../task.ts', import.meta.url,).href
            );
            /**
             The task names that file declares.
             */
            const declared = Object.keys((taskFile as { readonly default: Readonly<Record<string, unknown>> })
              .default,)
              .toSorted();
            /**
             The task names the workflow calls.
             */
            const called = invocations.map(function taskOf(invocation,) {
              return invocation.task;
            },)
              .toSorted();
            expect(called.length,).toBeGreaterThan(0,);
            for (const task of called) {
              expect(
                declared,
                `${task} is called by the workflow, so package/ssg/aquati.cat/task.ts must declare it: task-run refuses a package task file that does not hold the task`,
              ).toContain(task,);
            }
          },
        },),
        it({
          name: 'giving each task every option it refuses to run without',
          fn: async () => {
            for (const contract of TASK_CONTRACTS) {
              /**
               Every call of this task.
               */
              const calls = invocations.filter(function isThisTask(invocation,) {
                return invocation.task === contract.task;
              },);
              expect(calls.length, `${contract.task} is called by the workflow`,).toBeGreaterThan(0,);
              /**
               The flags this task cannot run without: the parse's own, then the guards inside the task.
               */
              const required = [
                ...contract.requiredByRequireOption,
                ...contract.requiredByGuard.map(function flagOf(guard,) {
                  return guard.flag;
                },),
              ];
              for (const invocation of calls) {
                for (const flag of required) {
                  expect(
                    flagsAmong({ words: invocation.words, },),
                    `${contract.task} refuses to run without ${flag}, and the ${invocation.job} job must give it: ${invocation.line}`,
                  ).toContain(flag,);
                }
              }
            }
          },
        },),
        it({
          name: 'giving each task only the options its own parser accepts',
          fn: async () => {
            for (const contract of TASK_CONTRACTS) {
              /**
               The flags this task accepts, read from the module that states them.
               */
              const accepted = await acceptedFlagsOf(contract,);
              for (const invocation of invocations.filter(function isThisTask(candidate,) {
                return candidate.task === contract.task;
              },)) {
                for (const flag of flagsAmong({ words: invocation.words, },)) {
                  expect(
                    accepted,
                    `${contract.task} refuses ${flag}, which the ${invocation.job} job gives it: ${invocation.line}`,
                  ).toContain(flag,);
                }
              }
            }
          },
        },),
      ],
    },),
    //endregion The workflow's calls

    //region The files the workflow hands between jobs

    describe({
      name: 'the artifacts the workflow hands between jobs',
      children: [
        it({
          name: 'uploading the built tree from where the build writes it and downloading it where the tasks read it',
          fn: async () => {
            /**
             Every move of the build artifact.
             */
            const moves = artifactMoves.filter(function isTheBuild(move,) {
              return move.name === 'site-dist';
            },);
            expect(moves.length, 'the build artifact is moved by the workflow',).toBeGreaterThan(0,);
            for (const move of moves) {
              expect(
                move.path,
                `the ${move.stepName} step of the ${move.job} job must name ${SITE_TREE}: every publish task resolves dist against the package folder, so a tree left at the workspace root is a tree no task reads`,
              ).toBe(SITE_TREE,);
            }
            // The release job packs the archive from the same tree, so its constant is held to the same path.
            expect(
              workflowText,
              'the release job packs its archive from the tree the publish tasks read',
            ).toContain(`const DIST_DIRECTORY = '${SITE_TREE}'`,);
          },
        },),
        it({
          name: 'downloading only artifacts some job uploads',
          fn: async () => {
            /**
             Every artifact name the workflow uploads.
             */
            const uploaded = artifactMoves.filter(function isUpload(move,) {
              return move.action === 'upload';
            },)
              .map(function nameOf(move,) {
                return move.name;
              },);
            /**
             Whether any job uploads one artifact name.
             */
            function isUploaded(name: string,): boolean {
              return uploaded.includes(name,);
            }
            /**
             Every move that downloads one.
             */
            const downloads = artifactMoves.filter(function isDownload(move,) {
              return move.action === 'download';
            },);
            expect(downloads.length, 'the workflow downloads an artifact',).toBeGreaterThan(0,);
            for (const move of downloads) {
              expect(
                isUploaded(move.name,),
                `the ${move.stepName} step of the ${move.job} job downloads ${move.name}, which no job uploads`,
              ).toBe(true,);
            }
          },
        },),
        it({
          name: 'uploading the sweep report from the folder the sweep writes it to',
          fn: async () => {
            /**
             The sweep module, which decides where a report goes when the caller names no folder.
             */
            const sweepSource = await packageModuleText('sweep/read-the-sweep-command-line.ts',);
            /**
             The folder name that module defaults to, read from the module rather than repeated here.
             */
            const folderMatch = /const DEFAULT_OUTPUT_FOLDER_NAME = '([^']+)';/.exec(sweepSource,);
            expect(folderMatch, 'the sweep still defaults its report folder by name',).not.toBeNull();
            /**
             The call that sweeps the downloaded build.
             */
            const sweepCall = invocations.find(function isTheSweep(invocation,) {
              return invocation.task === 'test:sweep';
            },);
            expect(sweepCall, 'the workflow sweeps a build',).toBeDefined();
            /**
             The tree the sweep was pointed at, which it resolves against the package folder.
             */
            const distWord = valueOf({
              words: sweepCall?.words ?? [],
              flag: '--dist',
            },);
            expect(distWord, 'the workflow names the tree to sweep',).toBeDefined();
            /**
             Where the sweep writes its report: beside the tree it swept.
             */
            const expected = join(
              dirname(SITE_TREE,),
              folderMatch?.[1] ?? '',
            );
            /**
             Every upload of the sweep's report.
             */
            const uploads = artifactMoves.filter(function isTheReport(move,) {
              return (move.action === 'upload') && (move.name === 'site-sweep-report');
            },);
            expect(uploads.length, 'the workflow uploads the sweep report',).toBeGreaterThan(0,);
            for (const upload of uploads) {
              expect(
                upload.path,
                `the ${upload.stepName} step of the ${upload.job} job must name ${expected}: test:sweep writes its report beside the tree it sweeps, and the workflow pointed it at ${String(distWord)} inside the package`,
              ).toBe(expected,);
            }
          },
        },),
      ],
    },),
    //endregion The files the workflow hands between jobs
  ],
},);
