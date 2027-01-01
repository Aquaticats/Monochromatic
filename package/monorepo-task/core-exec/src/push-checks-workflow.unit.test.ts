/**
 Pins the shape of `.github/workflows/push-checks.yml`: the one workflow every push check runs.

 The check chooser replaced nine per-push workflows with this one, so what used to be pinned by nine files is pinned
 here: the triggers, the concurrency rule, one record step per check guarded by that check's own outcome, every heavy
 job's `if` reading nothing but the plan, and the last job that turns the results into the commit's status.

 The file is read as text, because a workflow is checked exactly as the runner reads it, and every case names the check or
 the job it is about rather than a line number. The record step names are not typed here: they come from the catalogue
 through `recordStepNameOf`, so a check that renames its marker fails this suite instead of silently losing its record.

 @module
 */

import { readFileSync, } from 'node:fs';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  CHECK_CATALOGUE,
  fastSubsetTasksOf,
  jobVariableOf,
  MOST_NAMESPACE_LEGS,
  recordStepNameOf,
  repeatCommandsOf,
  type PushCheck,
} from '../dist/final/node/ci-push-checks-testing.mjs';
import {
  MOST_NAMESPACE_LEGS_OXLINT,
  MOST_NAMESPACE_LEGS_PACKAGE_TESTS,
} from '../dist/final/node/ci-push-checks-package-testing.mjs';
import { machinesChosenBy, } from './machines-a-runs-on-expression-chooses-from-fixture.ts';

//region Reading the workflow as the runner does

/**
 The repository root, which a test file does not run from: a test file runs from its package folder.
 */
const REPOSITORY_ROOT = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 The one workflow this suite pins.
 */
const WORKFLOW_PATH = join(
  REPOSITORY_ROOT,
  '.github',
  'workflows',
  'push-checks.yml',
);

/**
 The workflow's lines.
 */
const LINES: readonly string[] = readFileSync(
  WORKFLOW_PATH,
  'utf8',
).split('\n',);

/**
 The indentation of one job's key under `jobs:`.
 */
const JOB_INDENT = '  ';
/**
 The indentation of one job's own fields, one depth below its key.
 */
const JOB_FIELD_LEAD = '    ';
/**
 The prefix that opens a step.
 */
const STEP_LEAD = '      - ';
/**
 The indentation of a step's own fields.
 */
const STEP_FIELD_LEAD = '        ';
/**
 The job that holds the one checkout and the plan.
 */
const CHECK_CHOOSER_JOB = 'choose-checks';
/**
 The job that holds the quick checks.
 */
const QUICK_JOB = 'quick';
/**
 The job that turns every result into the commit's status.
 */
const STATUS_JOB = 'status';
/**
 How every job with a check starts its last step.
 */
const GATE_RUN = 'node package/monorepo-task/core-exec/src/ci-push-checks-job-gate.ts';
/**
 The checks whose command for a person is not the line their step runs: the scan and the manifest policy are run through
 the installed Git wrapper, since their steps read the runner's variables and a secret, the Kotlin linter's tests are
 run through their task, since their step writes the run's summary page, the Oxlint, closure rule, package tests, browser
 tests and Rust tests checks are run one named package at a time, and the Windows crate tests are run one crate at a time, since the firewall tests add rules to the runner's firewall.
 */
const NOT_THE_STEPS_OWN_COMMAND: ReadonlySet<string> = new Set([
  'forbidden-strings',
  'catalog-specifiers',
  'linter-kotlin',
  'compose-from-slint-kotlin-tests',
  'oxlint-packages',
  'closure-rust',
  'package-tests',
  'browser-tests',
  'rust-lint',
  'rust-tests',
  'container-tests',
  'fuzz',
  'music-player-desktop-tests',
  'windows-crate-tests',
  'windows-firewall-tests',
]);
/**
 The quick job's step that makes the one checkout every push reads.
 */
const CHECKOUT_STEP_NAME = 'Check out this commit';
/**
 The runner each platform of the catalogue runs on.
 */
const RUNNER_OF_PLATFORM = new Map<string, string>([
  ['linux', 'ubuntu-latest',],
  ['macos', 'macos-15',],
  ['windows', 'windows-latest',],
]);

/**
 The jobs whose machine the check chooser chooses, with the name of the cache volume each keeps on a Namespace machine.
 The last step of such a job ends green there, because Namespace keeps the volume only of a green job.
 */
const NAMESPACE_CACHE_TAG_OF_JOB = new Map<string, string>([
  ['closure-rust', 'nscloud-cache-tag-push-checks-closure-rust-with-file-times',],
  ['oxlint-packages', 'nscloud-cache-tag-push-checks-oxlint-packages-with-file-times',],
  ['package-tests', 'nscloud-cache-tag-push-checks-package-tests-with-file-times',],
  ['rust-lint', 'nscloud-cache-tag-push-checks-rust-lint-with-file-times',],
  ['rust-tests', 'nscloud-cache-tag-push-checks-rust-tests-with-file-times',],
],);

/**
 The checks that run on a runner their platform's label does not name, with the label each one declares.

 The two replaced host-evidence workflows disagreed on macOS and each job keeps what it ran: `readonly-semantic-bridge.yml`
 pinned `macos-15`, and `fs-id.yml` used `macos-latest`, which is the newest stable macOS GitHub offers. Both files were
 deleted on 2026-12-06, so the disagreement is recorded here rather than in a comment nobody reads.
 */
const RUNNER_OF_CHECK = new Map<string, string>([
  ['fs-id-macos', 'macos-latest',],
  // The keyboard suite's Ubuntu packages (libpipewire-0.3-0t64, libasound2t64) and its release job's runner are
  // Ubuntu 24.04's, not ubuntu-latest's Ubuntu 26.04.
  ['music-player-desktop-e2e', 'ubuntu-24.04',],
  // The sound tests run in the same job and read the same Ubuntu 24.04 packages.
  ['music-player-desktop-sound', 'ubuntu-24.04',],
]);

/**
 How many spaces start a line.
 */
function indentOf(line: string,): number {
  return line.length - line.trimStart()
    .length;
}

/**
 The lines below a key, ending at the first line indented no deeper than the key.

 A comment is never a line of the structure: YAML strips it before the runner reads the file, so this reader leaves it out
 of the question of where one block ends.

 @param lines - the lines to read

 @param keyAt - where the key stands

 @returns the key's own block, without the key line

 @example
 ```ts
 children({ lines: ['jobs:', '  quick:', '    runs-on: ubuntu-latest'], keyAt: 0 });
 ```
 */
function children({
  lines,
  keyAt,
}: {
  readonly lines: readonly string[];
  readonly keyAt: number;
},): readonly string[] {
  /**
   Every line after the key.
   */
  const below = lines.slice(
    keyAt + 1,
  );
  /**
   Where the block ends: the first line that is not blank and not deeper than the key.
   */
  const end = below.findIndex(function isOutside(line: string,): boolean {
    return (line.trim() !== '') && (!line.trim()
      .startsWith('#',)) && (indentOf(line,) <= indentOf(lines[keyAt] ?? '',));
  },);
  return end === (-1) ? below : below.slice(
    0,
    end,
  );
}

/**
 The line of the first top-level key with this name.

 @param key - the key's name, without its colon

 @returns its line number, or a negative number when the file names no such key

 @example
 ```ts
 keyLineOf({ key: 'permissions' });
 ```
 */
function keyLineOf({ key, }: { readonly key: string; },): number {
  return LINES.indexOf(`${key}:`,);
}

/**
 One job of the workflow: its id and its own lines.
 */
type WorkflowJob = {
  /**
   The job's id, as `jobs.<id>` spells it.
   */
  readonly id: string;
  /**
   The job's own lines, without its key.
   */
  readonly lines: readonly string[];
};

/**
 Every job of the workflow, in the order the file declares them.

 @returns each job's id and lines

 @throws {@link Error} When the file declares no `jobs:` key, which would make every case below vacuous

 @example
 ```ts
 jobsOf(); // [{ id: 'quick', lines: [...] }, ...]
 ```
 */
function jobsOf(): readonly WorkflowJob[] {
  /**
   Where the jobs key stands.
   */
  const keyAt = keyLineOf({ key: 'jobs', },);
  if (keyAt === (-1)) throw new Error(`${WORKFLOW_PATH} declares no jobs key`,);
  /**
   Every line of the jobs block.
   */
  const block = children({
    lines: LINES,
    keyAt,
  },);
  /**
   Each job, taken from its own key and the lines under it.
   */
  const jobs: WorkflowJob[] = [];
  for (let at = 0; at < block.length; at += 1) {
    /**
     The line being read.
     */
    const line = block[at] ?? '';
    if ((!line.startsWith(JOB_INDENT,)) || line.startsWith(`${JOB_INDENT} `,)) continue;
    if (!line.endsWith(':',)) continue;
    jobs.push({
      id: line.trim()
        .slice(
        0,
        -1,
        ),
      lines: children({
        lines: block,
        keyAt: at,
      },),
    },);
  }
  return jobs;
}

/**
 One job of the workflow, by its id.

 @param id - the job's id

 @returns the job

 @throws {@link Error} When the workflow declares no such job

 @example
 ```ts
 jobOf({ id: 'heavy-linux' });
 ```
 */
function jobOf({ id, }: { readonly id: string; },): WorkflowJob {
  for (const job of JOBS) {
    if (job.id === id) return job;
  }
  throw new Error(`${WORKFLOW_PATH} declares no job named ${id}`,);
}

/**
 One step of one job: its own lines, and the fields its own depth holds.
 */
type WorkflowStep = {
  /**
   The step's lines, its opening line included.
   */
  readonly lines: readonly string[];
  /**
   The step's own fields, by name, with their values trimmed.
   */
  readonly fields: ReadonlyMap<string, string>;
};

/**
 Every step of one job, in the order the job declares them.

 @param job - the job to read

 @returns each step's lines and fields

 @example
 ```ts
 stepsOf({ job: jobOf({ id: 'quick' }) });
 ```
 */
function stepsOf({ job, }: { readonly job: WorkflowJob; },): readonly WorkflowStep[] {
  /**
   Where each step begins, in the order the job declares them.
   */
  const opens: number[] = [];
  /**
   Where the steps begin. A list before that line, as the jobs under `needs:`, looks like steps and holds none.
   */
  const stepsAt = job.lines.indexOf('    steps:',);
  for (const [at, line,] of job.lines
    .entries()) {
    if ((stepsAt !== (-1)) && (at > stepsAt) && line.startsWith(STEP_LEAD,)) opens.push(at,);
  }
  return opens.map(function stepAt(open: number,): WorkflowStep {
    /**
     Where the following step begins, or the end of the job when this is the last one.
     */
    const next = opens.find(function after(candidate: number,): boolean {
      return candidate > open;
    },);
    /**
     This step's own lines.
     */
    const lines = job.lines.slice(
      open,
      next ?? job.lines.length,
    );
    /**
     The step's fields: the opening line's `name:` and every key at the step's own depth.
     */
    const fields = new Map<string, string>();
    for (const [at, line,] of lines.entries()) {
      /**
       The line with the step's opening dash removed, which is where the first field stands.
       */
      const bare = at === 0 ? line.slice(STEP_LEAD.length,) : line;
      /**
       The indentation a field of this step stands at, which is one depth below the dash.
       */
      const fieldIndent = at === 0 ? '' : STEP_FIELD_LEAD;
      if ((at !== 0) && ((!bare.startsWith(fieldIndent,)) || bare.startsWith(`${fieldIndent} `,))) continue;
      /**
       Where the field's name ends.
       */
      const colonAt = bare.indexOf(':',);
      if (colonAt <= 0) continue;
      fields.set(
        bare.slice(
          0,
          colonAt,
        )
          .trim(),
        bare.slice(colonAt + 1,)
          .trim(),
      );
    }
    return {
      lines,
      fields,
    };
  },);
}

/**
 The step each job takes the stored copy of the repository with.
 */
const STORED_COPY_STEP = 'Take the stored copy of the repository';

/**
 One job's text without the step that takes the stored copy, for a rule about the caches of the job's own.

 @param id - the job's id

 @returns the lines of its other steps

 @example
 ```ts
 textWithoutTheStoredCopy({ id: 'cargo-shadow-suite' });
 ```
 */
function textWithoutTheStoredCopy({ id, }: { readonly id: string; },): string {
  return stepsOf({ job: jobOf({ id, },), },)
    .filter(function isAnother(step: WorkflowStep,): boolean {
      return step.fields.get('name',) !== STORED_COPY_STEP;
    },)
    .flatMap(function linesOf(step: WorkflowStep,): readonly string[] {
      return step.lines;
    },)
    .join('\n',);
}

/**
 The value of one key of a block of lines, at whatever depth the key stands.

 @param lines - the block to read

 @param key - the key's own name, without its colon

 @returns the value, or an empty string when the block names no such key

 @example
 ```ts
 valueOfKey({ lines: jobHeaderOf({ job }), key: 'if' });
 ```
 */
function valueOfKey({
  lines,
  key,
}: {
  readonly lines: readonly string[];
  readonly key: string;
},): string {
  for (const line of lines) {
    /**
     The line without its indentation, which is where the key stands.
     */
    const trimmed = line.trim();
    if (!trimmed.startsWith(`${key}:`,)) continue;
    return trimmed.slice(key.length + 1,)
      .trim();
  }
  return '';
}

/**
 One job's own fields, which end where its steps begin.

 @param job - the job to read

 @returns the job's header lines, without its steps

 @example
 ```ts
 jobHeaderOf({ job: jobOf({ id: 'quick' }) });
 ```
 */
function jobHeaderOf({ job, }: { readonly job: WorkflowJob; },): readonly string[] {
  /**
   Where the job's steps begin.
   */
  const stepsAt = job.lines.findIndex(function isSteps(line: string,): boolean {
    return line.trim() === 'steps:';
  },);
  return stepsAt === (-1) ? job.lines : job.lines.slice(
    0,
    stepsAt,
  );
}

/**
 The job ids one job waits for, as its `needs` key spells them, empty for a job that waits for none.

 @param job - the job to read

 @returns each needed job's id

 @example
 ```ts
 needsOf({ job: jobOf({ id: 'quick' }) }); // ['choose-checks']
 ```
 */
function needsOf({ job, }: { readonly job: WorkflowJob; },): readonly string[] {
  /**
   The job's header, where the key stands.
   */
  const header = jobHeaderOf({ job, },);
  /**
   Where the `needs:` key stands.
   */
  const at = header.findIndex(function isKey(line: string,): boolean {
    const trimmed = line.trim();
    return (trimmed === 'needs:') || trimmed.startsWith('needs: ',);
  },);
  if (at === (-1)) return [];
  /**
   The value written on the key's own line, as a single job id names it.
   */
  const inline = (header[at] ?? '').trim()
    .slice('needs:'.length,)
    .trim();
  if (inline !== '') return [inline,];
  return children({
    lines: header,
    keyAt: at,
  },)
    .filter(function isItem(line: string,): boolean {
      return (!line.trim()
        .startsWith('#',)) && line.trim()
          .startsWith('-',);
    },)
    .map(function id(line: string,): string {
      return line.trim()
        .slice(1,)
        .trim();
    },);
}

/**
 Whether a block of lines declares a key, at any depth.

 @param lines - the block to read

 @param key - the key's own name, without its colon

 @returns whether the key is there

 @example
 ```ts
 declares({ lines: job.lines, key: 'concurrency' });
 ```
 */
function declares({
  lines,
  key,
}: {
  readonly lines: readonly string[];
  readonly key: string;
},): boolean {
  return lines.some(function isKey(line: string,): boolean {
    return line.trim() === `${key}:`;
  },);
}

/**
 The steps of one job that are record steps.

 @param job - the job to read

 @returns one entry per record step, with the check id the name declares

 @example
 ```ts
 recordStepsOf({ job: jobOf({ id: 'quick' }) });
 ```
 */
function recordStepsOf({ job, }: { readonly job: WorkflowJob; },): readonly {
  readonly name: string;
  readonly check: PushCheck;
  readonly step: WorkflowStep
}[] {
  /**
   Every check by the record step it is written by, so a step's name is matched without searching the catalogue.
   */
  return stepsOf({ job, },)
    .flatMap(function recordOf(step: WorkflowStep,) {
      /**
       The step's name.
       */
      const name = step.fields.get('name',) ?? '';
      /**
       The check that name records, when it records one: a literal record step name, or one that carries a state token
       after the catalogue's name.
       */
      for (const check of CHECK_CATALOGUE) {
        const base = recordStepNameOf({ check, },);
        if ((name === base) || name.startsWith(`${base} `,)) {
          return [{
            name,
            check,
            step,
          },];
        }
      }
      return [];
    },);
}

/**
 Every job of the workflow, read once because every case reads them.
 */
const JOBS: readonly WorkflowJob[] = jobsOf();

/**
 The step outcome one heavy check's record step is guarded by: the loop's own answer for a fast-subset task, and the
 check step's own outcome for a check that runs as a step of its own.

 A record step is never the step that runs the check, so the outcome it tests is the runner's report of the work and not
 its own conclusion.

 @param check - the check whose record step is guarded

 @returns the expression text the guard must carry

 @example
 ```ts
 outcomeGuardOf({ check: CHECK_CATALOGUE[0] });
 ```
 */
function outcomeGuardOf({ check, }: { readonly check: PushCheck; },): string {
  return LOOPED_TASK_IDS.has(check.id,)
    ? `steps.tasks.outputs.${check.id}-outcome == 'success'`
    : `steps.${check.id}.outcome == 'success'`;
}

/**
 The checks the check chooser runs in the quick job.
 */
const QUICK_CHECKS = CHECK_CATALOGUE.filter(function isQuick(check: PushCheck,): boolean {
  return check.job === QUICK_JOB;
},);

/**
 The checks the check chooser runs in a heavy job.
 */
const HEAVY_CHECKS = CHECK_CATALOGUE.filter(function isHeavy(check: PushCheck,): boolean {
  return check.job !== QUICK_JOB;
},);

/**
 The leads of the values the runner fills in only inside an expression: a bare one reaches a step as that literal text,
 which run 47671949236's heavy Linux job did with the plan's `checks-run` answer.
 */
const RUNNER_VALUE_LEADS: readonly string[] = [
  'needs.',
  'steps.',
  'github.',
  'secrets.',
  'vars.',
  'matrix.',
  'env.',
  'inputs.',
  'runner.',
];

/**
 Whether a character may stand in a step id, which is what `steps.<id>` names.
 */
function isStepIdCharacter(character: string,): boolean {
  return ((character >= 'a') && (character <= 'z'))
    || ((character >= 'A') && (character <= 'Z'))
    || ((character >= '0') && (character <= '9'))
    || (character === '_') || (character === '-');
}

/**
 Every step id one job-output expression reads through `steps.<id>`.

 @param options - the expression

 @returns each id, in the order the expression names them

 @example
 ```ts
 stepsNamedIn({ text: '${{ steps.tasks.outputs.lint-outcome }}' }); // ['tasks']
 ```
 */
function stepsNamedIn({ text, }: { readonly text: string; },): readonly string[] {
  /**
   The prefix `steps.<id>` opens with.
   */
  const lead = 'steps.';
  /**
   Every id the expression names.
   */
  const ids: string[] = [];
  /**
   Where the next `steps.` stands.
   */
  let from = text.indexOf(lead,);
  while (from !== (-1)) {
    /**
     Where the id after it ends.
     */
    let end = from + lead.length;
    while ((end < text.length) && isStepIdCharacter(text[end] ?? '',)) end += 1;
    /**
     The id itself.
     */
    const id = text.slice(from + lead.length, end,);
    if (id !== '') ids.push(id,);
    from = text.indexOf(lead, end,);
  }
  return ids;
}

/**
 The ids of the checks the heavy Linux job's loop runs, which the job publishes from the loop's step rather than from a
 step of their own.
 */
const LOOPED_TASK_IDS: ReadonlySet<string> = new Set(fastSubsetTasksOf()
  .map(function idOf(task,): string {
    return task.id;
  },),);

/**
 The job ids the catalogue names, without the quick job's.
 */
const HEAVY_JOB_IDS: readonly string[] = [...new Set(HEAVY_CHECKS.map(function jobOfCheck(check: PushCheck,): string {
  return check.job;
},),),].toSorted(function byId(left: string, right: string,): number {
  return left.localeCompare(right,);
},);

//endregion Reading the workflow as the runner does

/**
 The jobs that call a workflow for a check, by the check's own job, which waits for them and takes over their result.
 */
const CALLED_JOB_OF: ReadonlyMap<string, readonly string[]> = new Map([
  ['closure-rust', ['closure-rust-rented-run',],],
  ['music-player-desktop-tests', ['music-player-desktop-tests-run',],],
  ['rust-lint', ['rust-lint-rented-run',],],
  ['rust-tests', ['rust-tests-rented-run',],],
],);

await describe({
  name: 'push-checks workflow',
  children: [
    //region The controls
    describe({
      name: 'the reader',
      children: [
        it({
          name: 'finds the jobs, their steps and their record steps, so no case below can pass by reading nothing',
          fn: async () => {
            expect(JOBS.length,).toBeGreaterThan(2,);
            expect(JOBS.map(function idOf(job: WorkflowJob,): string {
              return job.id;
            },),).toContain(CHECK_CHOOSER_JOB,);
            expect(JOBS.map(function idOf(job: WorkflowJob,): string {
              return job.id;
            },),).toContain(QUICK_JOB,);
            expect(JOBS.map(function idOf(job: WorkflowJob,): string {
              return job.id;
            },),).toContain(STATUS_JOB,);
            expect(stepsOf({ job: jobOf({ id: CHECK_CHOOSER_JOB, },), },).length,).toBeGreaterThan(1,);
            expect(recordStepsOf({ job: jobOf({ id: CHECK_CHOOSER_JOB, },), },).length,).toBeGreaterThan(1,);
            expect(stepsOf({ job: jobOf({ id: QUICK_JOB, },), },).length,).toBeGreaterThan(1,);
            expect(recordStepsOf({ job: jobOf({ id: QUICK_JOB, },), },).length,).toBeGreaterThan(1,);
          },
        },),
        it({
          name: 'gives every job only keys GitHub accepts, and no key that opens an empty block, so the file is never refused at startup',
          fn: async () => {
            /**
             The keys GitHub's workflow syntax accepts under one job.
             */
            const acceptedJobKeys = new Set<string>([
              'name', 'permissions', 'needs', 'if', 'runs-on', 'snapshot', 'environment', 'concurrency', 'outputs', 'env',
              'defaults', 'steps', 'timeout-minutes', 'strategy', 'continue-on-error', 'container', 'services', 'uses',
              'with', 'secrets',
            ],);
            /**
             What each job holds that GitHub would refuse, as job id and the offending key.
             */
            const refused: string[] = [];
            for (const job of JOBS) {
              for (const [at, line,] of job.lines.entries()) {
                /**
                 A field of the job itself: exactly one depth below the job's key.
                 */
                // oxlint-disable-next-line no-restricted-syntax/no-regex -- why regex: a workflow job field is one fixed YAML line, and two named groups read its key and value; input-bound: one workflow line; backtracking-safety: anchored character classes with no nested repetition.
                const field = /^ {4}(?<key>[A-Za-z_][\w-]*):(?<rest>.*)$/u.exec(line,);
                if (field === null) continue;
                /**
                 The field's key.
                 */
                const key = field.groups?.key ?? '';
                if (!acceptedJobKeys.has(key,)) refused.push(`${job.id}: ${key} is not a job key`,);
                if ((field.groups?.rest ?? '').trim() !== '') continue;
                /**
                 The first line after the field that is part of the structure, which YAML reads without comments.
                 */
                const next = job.lines.slice(at + 1,)
                  .find(function isStructure(candidate: string,): boolean {
                    return (candidate.trim() !== '') && (!candidate.trim()
                      .startsWith('#',));
                  },);
                if ((next === undefined) || (indentOf(next,) <= indentOf(line,))) refused.push(`${job.id}: ${key} opens an empty block`,);
              }
            }
            expect(refused,).toEqual([],);
          },
        },),
        it({
          name: 'checks out, in every job that runs a program from the repository, a sparse pattern that covers that program',
          fn: async () => {
            /**
             Each job's program that its own checkout leaves out, as job id and program path.
             */
            const uncovered: string[] = [];
            for (const job of JOBS) {
              /**
               The repository programs the job's steps run with node.
               */
              const programs = job.lines.flatMap(function programOf(line: string,): readonly string[] {
                // oxlint-disable-next-line no-restricted-syntax/no-regex -- why regex: a workflow step runs one fixed `run: node <file>.ts` line and the test reads the program path; input-bound: one workflow line; backtracking-safety: one bounded non-space word.
                const run = /run: node (?<program>\S+\.ts)\b/u.exec(line,);
                return run === null ? [] : [run.groups?.program ?? '',];
              },);
              /**
               Where the job's sparse-checkout list starts, when its checkout narrows the tree at all.
               */
              const sparseAt = job.lines.findIndex(function isSparseList(line: string,): boolean {
                return line.trim()
                  .startsWith('sparse-checkout:',);
              },);
              if (sparseAt === (-1)) continue;
              /**
               The patterns the list holds: the value on its own line, or the deeper lines of its block, comments left out.
               */
              const inline = (job.lines[sparseAt] ?? '').trim()
                .slice('sparse-checkout:'.length,)
                .trim();
              const patterns = (inline !== '') && (inline !== '|')
                ? [inline,]
                : children({ lines: job.lines, keyAt: sparseAt, },)
                  .map(function trimmed(line: string,): string {
                    return line.trim();
                  },)
                  .filter(function isPattern(line: string,): boolean {
                    return (line !== '') && (!line.startsWith('#',));
                  },);
              for (const program of programs) {
                /**
                 Whether one pattern names the program's folder or a folder above it.
                 */
                const covered = patterns.some(function covers(pattern: string,): boolean {
                  /**
                   The pattern without the trailing slash or the trailing double star that marks a folder.
                   */
                  /* oxlint-disable no-restricted-syntax/no-regex -- why regex: a sparse-checkout pattern's folder marker is a fixed trailing `/**` or `/`; input-bound: one pattern line of the workflow; backtracking-safety: each anchored pattern matches one fixed suffix with no repetition. */
                  const folder = pattern.replace(/\/\*\*$/u, '',)
                    .replace(/\/$/u, '',);
                  /* oxlint-enable no-restricted-syntax/no-regex */
                  return program.startsWith(`${folder}/`,);
                },);
                if (!covered) uncovered.push(`${job.id}: ${program}`,);
              }
            }
            expect(uncovered,).toEqual([],);
          },
        },),
      ],
    },),
    //endregion The controls
    //region The triggers and the permissions
    describe({
      name: 'its triggers',
      children: [
        it({
          name: 'run on a push to main, a pull request and a merge group for main, every day and on a manual dispatch',
          fn: async () => {
            /**
             The `on:` block, which holds one key per event.
             */
            const triggers = children({
              lines: LINES,
              keyAt: keyLineOf({ key: 'on', },),
            },);
            for (const event of ['push', 'pull_request', 'merge_group',]) {
              /**
               The event's own block.
               */
              const block = children({
                lines: triggers,
                keyAt: triggers.indexOf(`${JOB_INDENT}${event}:`,),
              },);
              expect(block,).toContain('    branches: [\'main\']',);
            }
            expect(triggers,).toContain('  schedule:',);
            expect(triggers.some(function isCron(line: string,): boolean {
              return line.includes('cron:',);
            },),).toBe(true,);
            expect(triggers,).toContain('  workflow_dispatch:',);
          },
        },),
        it({
          name: 'read the Actions API, attestations and the contents, and write nothing, with no check-run annotation permission because jobs are no longer replaced while they wait',
          fn: async () => {
            /**
             The `permissions:` block.
             */
            const permissions = children({
              lines: LINES,
              keyAt: keyLineOf({ key: 'permissions', },),
            },);
            expect(permissions,).toContain('  actions: read',);
            expect(permissions,).toContain('  attestations: read',);
            expect(permissions,).toContain('  contents: read',);
            // A waiting run is replaced as a whole before its jobs start; no job waits in a group of its own and no
            // job annotation is read any more.
            expect(permissions,).not.toContain('  checks: read',);
            expect(permissions.some(function isWrite(line: string,): boolean {
              return line.trim()
                .endsWith('write',);
            },),).toBe(false,);
          },
        },),
      ],
    },),
    //endregion The triggers and the permissions
    //region The concurrency
    describe({
      name: 'its concurrency',
      children: [
        it({
          name: 'runs one whole run at a time per event and ref with one newer waiting, each run started by hand on its own, and ends a running run only for a newer commit of its pull request',
          fn: async () => {
            /**
             Where the workflow's own concurrency key stands.
             */
            const keyAt = keyLineOf({ key: 'concurrency', },);
            expect(keyAt,).toBeGreaterThanOrEqual(0,);
            /**
             The workflow's concurrency block.
             */
            const concurrency = children({
              lines: LINES,
              keyAt,
            },);
            // A push run finishes every job it selected, because the next one starts from its records. A run of a pull request
            // leaves no record, and the next one looks at the whole request again.
            expect(valueOfKey({ lines: concurrency, key: 'cancel-in-progress', },),).toBe(`\${{ github.event_name == 'pull_request' }}`,);
            /**
             The group, one per event and ref, and one per run started by hand.
             */
            const group = valueOfKey({ lines: concurrency, key: 'group', },);
            expect(group,).toContain('github.event_name',);
            expect(group,).toContain('github.ref',);
            expect(group,).toBe(
              `\${{ github.workflow }}-\${{ github.event_name }}-\${{ github.event_name == 'workflow_dispatch' && github.run_id || github.ref }}`,
            );
          },
        },),
        it({
          name: 'gives every job after the plan that runs on a machine a concurrency group of its own, so no job competes with the workflow group',
          fn: async () => {
            for (const job of JOBS) {
              /**
               Whether the job calls a reusable workflow, which has no runner of its own.
               */
              const callsWorkflow = jobHeaderOf({ job, },)
                .some(function calls(line: string,): boolean {
                  return line.trim()
                    .startsWith('uses:',);
                },);
              /**
               Whether this is the check chooser's job, which owns no slot and runs before every other job.
               */
              const isPlan = job.id === CHECK_CHOOSER_JOB;
              expect(declares({
                lines: job.lines,
                key: 'concurrency',
              },),).toBe((!callsWorkflow) && (!isPlan),);
            }
          },
        },),
      ],
    },),
    //endregion The concurrency
    //region The download limit
    describe({
      name: 'its limit for a crawling download',
      children: [
        it({
          name: 'ends a download under the limit unless the input or the repository variable says not to, and sets none where the checkout asks for files late',
          fn: async () => {
            /**
             The workflow's own environment.
             */
            const environment = children({
              lines: LINES,
              keyAt: keyLineOf({ key: 'env', },),
            },);
            expect(valueOfKey({ lines: environment, key: 'GIT_HTTP_LOW_SPEED_LIMIT', },),).toBe(
              `\${{ (inputs.no-enforce-download-speed || vars.NO_ENFORCE_DOWNLOAD_SPEED == 'true') && '0' || '1000000' }}`,
            );
            expect(LINES.includes('      no-enforce-download-speed:',),).toBe(true,);
            for (const job of JOBS) {
              /**
               Whether the job's checkout or a later fetch asks for file contents only after the fetch.
               */
              const asksLate = job.lines
                .some(function isLate(line: string,): boolean {
                  /**
                   The line without its indentation.
                   */
                  const text = line.trim();
                  return text.startsWith('filter: blob:none',)
                    || text.startsWith('sparse-checkout:',)
                    || (text.startsWith('run: git fetch ',) && text.includes(' --filter=blob:none ',));
                },);
              expect(job.lines
                .includes("      GIT_HTTP_LOW_SPEED_LIMIT: '0'",),).toBe(asksLate,);
            }
          },
        },),
        it({
          name: 'gives a job that downloads every file late a first try with the limit and a second one without it',
          fn: async () => {
            /**
             The jobs that ask for every file after their fetch.
             */
            const late = JOBS.filter(function asksForAll(job,): boolean {
              return job.lines
                .includes('          filter: blob:none',);
            },);
            expect(late.length,).toBeGreaterThan(0,);
            for (const job of late) {
              /**
               The job's checkouts, each from its action to the next step.
               */
              const [
                before = '',
                first = '',
                again = '',
                ...more
              ] = job.lines
                .join('\n',)
                .split('uses: actions/checkout@',);
              expect(more,).toStrictEqual([],);
              expect(before.endsWith('        id: checkout\n        continue-on-error: true\n        ',),).toBe(true,);
              expect(first,).toContain("          GIT_HTTP_LOW_SPEED_LIMIT: ${{ (inputs.no-enforce-download-speed",);
              expect(first,).toContain(`        if: \${{ steps.checkout.outcome == 'failure' }}`,);
              expect(again,).toContain('          filter: blob:none',);
              expect(again.split('      - name: ',)[0],).not.toContain('GIT_HTTP_LOW_SPEED_LIMIT',);
            }
          },
        },),
      ],
    },),
    //endregion The download limit
    //region The quick job's setup
    describe({
      name: "the quick job's setup",
      children: [
        it({
          name: 'gives the scanner install the token the release read and the provenance check need, and hands its failure to that one check rather than to every check behind it',
          fn: async () => {
            /**
             The quick job's steps, in the order the runner runs them.
             */
            const steps = stepsOf({ job: jobOf({ id: QUICK_JOB, },), },);
            /**
             The step that installs the scanner the scan reads.
             */
            const install = steps.find(function isInstall(step: WorkflowStep,): boolean {
              return (step.fields.get('run',) ?? '').endsWith('forbidden-strings-cli-install.ts',);
            },);
            expect(install,).toBeDefined();
            /**
             The install step's whole text, which holds its environment block.
             */
            const text = (install?.lines ?? []).join('\n',);
            // `gh attestation verify` reads the token from GH_TOKEN in a workflow, and without it the step ended with
            // status 4 in run 47671949236 before any check behind it started.
            expect(text,).toContain(`GH_TOKEN: \${{ github.token }}`,);
            expect(install?.fields.get('continue-on-error',),).toBe('true',);
            /**
             The scan the install exists for.
             */
            const scan = steps.find(function isScan(step: WorkflowStep,): boolean {
              return (step.fields.get('id',) ?? '') === 'forbidden-strings';
            },);
            expect(scan,).toBeDefined();
            expect(scan?.fields.get('if',) ?? '',).toContain('!cancelled()',);
          },
        },),
        it({
          name: 'starts every quick check on the plan\'s own answer alone, so a setup step that fails never skips a check',
          fn: async () => {
            /**
             The quick job's steps, in the order the runner runs them.
             */
            const steps = stepsOf({ job: jobOf({ id: QUICK_JOB, },), },);
            for (const check of QUICK_CHECKS) {
              /**
               The check's own step.
               */
              const step = steps.find(function isThisCheck(candidate: WorkflowStep,): boolean {
                return (candidate.fields.get('id',) ?? '') === check.id;
              },);
              expect(step,).toBeDefined();
              if (step === undefined) continue;
              /**
               What the step starts on.
               */
              const guard = step.fields.get('if',) ?? '';
              expect(guard,).toContain('!cancelled()',);
              expect(guard,).toContain(`check-${check.id}-runs == 'true'`,);
            }
          },
        },),
        it({
          name: 'runs the root lint tasks in the quick job after the dependency preparation, each with its own task, record and output',
          fn: async () => {
            /**
             The quick job's steps, in the order the runner runs them.
             */
            const steps = stepsOf({ job: jobOf({ id: QUICK_JOB, },), },);
            /**
             Where the dependency preparation runs.
             */
            const prepareAt = steps.findIndex(function isPrepare(step: WorkflowStep,): boolean {
              return step.fields.get('name',) === 'Prepare the pnpm dependencies and the gitignored local outputs';
            },);
            expect(prepareAt,).toBeGreaterThanOrEqual(0,);
            /**
             The root lint checks the quick job runs and their Pants tasks.
             */
            const tasks = new Map([
              ['lint-agents-rules', '//:lint.agents-rules',],
              ['lint-chromapm-cache-folder-names', '//:lint.chromapm-cache-folder-names',],
              ['lint-forced-removal-record-amendments', '//:lint.forced-removal-record-amendments',],
              ['lint-pnpm-overrides', '//:lint.pnpm-overrides',],
              ['lint-skills', '//:lint.skills',],
            ],);
            for (const [id, task, ] of tasks) {
              /**
               The catalogue's check of this id.
               */
              const check = CHECK_CATALOGUE.find(function isThis(candidate: PushCheck,): boolean {
                return candidate.id === id;
              },);
              if (check === undefined) throw new Error(`the catalogue names no ${id} check`,);
              expect(check.task,).toBe(task,);
              /**
               Where the check's own step runs.
               */
              const checkAt = steps.findIndex(function isThisCheck(step: WorkflowStep,): boolean {
                return (step.fields.get('id',) ?? '') === id;
              },);
              expect(checkAt,).toBeGreaterThan(prepareAt,);
              expect(steps[checkAt]?.fields.get('run',),).toBe(
                `pants --no-pantsd ${id === 'lint-skills' ? 'run' : 'export-codegen'} ${task}`,
              );
              /**
               The record step the check follows.
               */
              const record = steps.find(function isRecord(step: WorkflowStep,): boolean {
                return (step.fields.get('name',) ?? '') === recordStepNameOf({ check },);
              },);
              expect(record,).toBeDefined();
            }
          },
        },),
        it({
          name: 'runs the Oxlint package check in its own job, with the plan\'s range and package list, so no other check waits behind it',
          fn: async () => {
            /**
             The Oxlint job.
             */
            const job = jobOf({ id: 'oxlint-packages', },);
            expect(job.id,).not.toBe(QUICK_JOB,);
            expect(needsOf({ job, },),).toStrictEqual(['choose-checks',],);
            /**
             The Oxlint job's steps, in the order the runner runs them.
             */
            const steps = stepsOf({ job, },);
            /**
             Where the dependency preparation runs.
             */
            const prepareAt = steps.findIndex(function isPrepare(step: WorkflowStep,): boolean {
              return step.fields.get('name',) === 'Prepare the pnpm dependencies and the gitignored local outputs';
            },);
            /**
             Where the Oxlint package check runs.
             */
            const oxlintAt = steps.findIndex(function isOxlint(step: WorkflowStep,): boolean {
              return (step.fields.get('id',) ?? '') === 'oxlint-packages';
            },);
            expect(prepareAt,).toBeGreaterThanOrEqual(0,);
            expect(oxlintAt,).toBeGreaterThan(prepareAt,);
            expect(steps[oxlintAt]?.fields.get('run',),).toContain('ci-push-checks-oxlint-changed.ts',);
            /**
             The lint step's whole text, which holds its environment block.
             */
            const lintText = (steps[oxlintAt]?.lines ?? []).join('\n',);
            expect(lintText,).toContain(`SINCE: \${{ needs.choose-checks.outputs.check-oxlint-packages-since }}`,);
            expect(lintText,).toContain(`PACKAGES: \${{ needs.choose-checks.outputs.check-oxlint-packages-packages }}`,);
            expect(lintText,).toContain(`SHARD: \${{ matrix.shard }}/\${{ matrix.shards }}`,);
            /**
             The job's matrix, which expands the shards the plan computed and lets every leg finish when one is red.
             */
            const theJobText = job.lines.join('\n',);
            expect(theJobText,).toContain('strategy:');
            expect(theJobText,).toContain('fail-fast: false');
            expect(theJobText,).toContain(`include: \${{ fromJSON(needs.choose-checks.outputs.check-oxlint-packages-matrix) }}`,);
            // A shard whose step failed ends red through the job's last step, which every job with a check carries.
            expect(steps.at(-1,)?.fields.get('run',),).toBe(GATE_RUN,);
            // The quick job's checks and the heavy Linux job do not carry the linter and do not need its job.
            expect(stepsOf({ job: jobOf({ id: QUICK_JOB, },), },)
              .some(function isOxlint(candidate: WorkflowStep,): boolean {
                return (candidate.fields.get('id',) ?? '') === 'oxlint-packages';
              },),).toBe(false,);
            expect(valueOfKey({
              lines: jobHeaderOf({ job: jobOf({ id: 'heavy-linux', },), },),
              key: 'needs',
            },),).not.toContain('oxlint-packages',);
          },
        },),
        ...[
          'package-tests',
          'browser-tests',
        ].map(function startLimitOfJob(id: string,) {
          return it({
            name: `stops a ${id} leg from starting packages well before the job's own limit, so its record step still runs`,
            fn: async () => {
              /**
               The job.
               */
              const job = jobOf({ id, },);
              /**
               The minutes after which the runner ends the job, its record step unrun.
               */
              const jobLimit = Number(valueOfKey({
                lines: jobHeaderOf({ job, },),
                key: 'timeout-minutes',
              },),);
              /**
               The step that runs the packages.
               */
              const step = stepsOf({ job, },)
                .find(function isCheckStep(candidate: WorkflowStep,): boolean {
                  return (candidate.fields.get('id',) ?? '') === id;
                },);
              /**
               The line that gives the program its start limit.
               */
              const limitLine = (step?.lines ?? []).find(function namesLimit(line: string,): boolean {
                return line.includes('START_LIMIT_MINUTES:',);
              },) ?? '';
              /**
               The minutes after which the program starts no further package.
               */
              const startLimit = Number(limitLine.slice(limitLine.indexOf("'",) + 1, limitLine.lastIndexOf("'",),),);
              expect(startLimit,).toBeGreaterThan(0,);
              // A package's builds and tests are three Pants processes with a time limit of fifteen minutes each.
              expect(jobLimit - startLimit,).toBeGreaterThanOrEqual(3 * 15,);
            },
          },);
        },),
        it({
          name: 'runs the closure rule check in its own job with the Rust toolchain, the Dylint tools and the system libraries, and feeds the library list through an environment variable',
          fn: async () => {
            /**
             The closure rule job.
             */
            const job = jobOf({ id: 'closure-rust', },);
            expect(job.id,).not.toBe(QUICK_JOB,);
            expect(needsOf({ job, },),).toStrictEqual(['choose-checks', 'closure-rust-rented-run',],);
            expect(valueOfKey({
              lines: jobHeaderOf({ job, },),
              key: 'runs-on',
            },).startsWith(`\${{ (matrix.namespace != true) && 'ubuntu-latest' || `,),).toBe(true,);
            expect(valueOfKey({
              lines: jobHeaderOf({ job, },),
              key: 'if',
            },),).toContain(`needs.choose-checks.outputs.check-closure-rust-runs == 'true'`,);
            /**
             The closure rule job's steps, in the order the runner runs them.
             */
            const steps = stepsOf({ job, },);
            /**
             The whole job text, which holds its matrix and gates.
             */
            const jobText = job.lines.join('\n',);
            expect(jobText,).toContain('strategy:');
            expect(jobText,).toContain('fail-fast: false');
            expect(jobText,).toContain(`include: \${{ fromJSON(needs.choose-checks.outputs.check-closure-rust-matrix) }}`,);
            expect(steps.at(-1,)?.fields.get('run',),).toBe(GATE_RUN,);
            /**
             The step that installs the Rust toolchain and the component the closure rule reads.
             */
            const rust = steps.find(function isRust(step: WorkflowStep,): boolean {
              return (step.fields.get('uses',) ?? '').endsWith('rust-toolchain-setup');
            },);
            expect((rust?.lines ?? []).join('\n',),).toContain('components: rustc-dev',);
            /**
             The step that installs the Dylint tools and the linter.
             */
            const tools = steps.find(function isTools(step: WorkflowStep,): boolean {
              return (step.fields.get('uses',) ?? '').endsWith('repo-tools-setup');
            },);
            expect((tools?.lines ?? []).join('\n',),).toContain('tools: cargo-dylint dylint-link monochromatic-lint zig',);
            /**
             The step that resolves the Ubuntu packages the selected Rust packages need.
             */
            const librariesAt = steps.findIndex(function isLibraries(step: WorkflowStep,): boolean {
              return (step.fields.get('id',) ?? '') === 'closure-libraries';
            },);
            expect(librariesAt,).toBeGreaterThanOrEqual(0,);
            expect((steps[librariesAt]?.lines ?? []).join('\n',),).toContain('ci-push-checks-closure-libraries.ts',);
            // Without the leg, every leg would install the libraries of all packages.
            expect((steps[librariesAt]?.lines ?? []).join('\n',),).toContain(
              `SHARD: \${{ matrix.shard }}/\${{ matrix.shards }}`,
            );
            /**
             The step that installs the Ubuntu packages, which must read them through an environment variable.
             */
            const install = steps.find(function isInstall(step: WorkflowStep,): boolean {
              return step.lines.some(function namesInstall(line: string,): boolean {
                return line.includes('ci-push-checks-system-libraries-install.ts',);
              },);
            },);
            expect(install,).toBeDefined();
            const installText = (install?.lines ?? []).join('\n',);
            expect(installText,).toContain(`LIBRARIES: \${{ steps.closure-libraries.outputs.libraries }}`,);
            expect(installText,).toContain('run: node package/monorepo-task/core-exec/src/ci-push-checks-system-libraries-install.ts',);
            // The command holds no expression; the value reaches the step only through the environment.
            expect(install?.fields.get('run',) ?? '',).not.toContain('${{');
            /**
             The step that runs the closure rule check.
             */
            const lintAt = steps.findIndex(function isLint(step: WorkflowStep,): boolean {
              return (step.fields.get('id',) ?? '') === 'closure-rust';
            },);
            expect(lintAt,).toBeGreaterThan(librariesAt,);
            /**
             The step that prepares what Ubuntu packages alone do not cover; it reads its folders as the check does.
             */
            const prepareAt = steps.findIndex(function isPrepare(step: WorkflowStep,): boolean {
              return (step.fields.get('run',) ?? '').includes('ci-push-checks-closure-prepare.ts',);
            },);
            expect(prepareAt,).toBeGreaterThan(librariesAt,);
            expect(lintAt,).toBeGreaterThan(prepareAt,);
            const prepareText = (steps[prepareAt]?.lines ?? []).join('\n',);
            expect(prepareText,).toContain(`PACKAGES: \${{ needs.choose-checks.outputs.check-closure-rust-packages }}`,);
            expect(prepareText,).toContain(`SHARD: \${{ matrix.shard }}/\${{ matrix.shards }}`,);
            const lintStep = steps[lintAt];
            expect(lintStep?.fields.get('continue-on-error',),).toBe('true',);
            expect(lintStep?.fields.get('run',),).toContain('ci-push-checks-closure-changed.ts',);
            const lintText = (lintStep?.lines ?? []).join('\n',);
            expect(lintText,).toContain(`PACKAGES: \${{ needs.choose-checks.outputs.check-closure-rust-packages }}`,);
            expect(lintText,).toContain(`SHARD: \${{ matrix.shard }}/\${{ matrix.shards }}`,);
            expect(lintStep?.fields.get('run',) ?? '',).not.toContain('${{');
          },
        },),
        it({
          name: 'rents a machine for the closure rule check through the workflow Google signs in to, and does the check here when none can be rented',
          fn: async () => {
            /**
             The job that calls the workflow which rents the machine.
             */
            const called = jobOf({ id: 'closure-rust-rented-run', },);
            expect(needsOf({ job: called, },),).toStrictEqual(['choose-checks',],);
            expect(valueOfKey({
              lines: jobHeaderOf({ job: called, },),
              key: 'if',
            },),).toBe(`\${{ !cancelled() && needs.choose-checks.outputs.check-closure-rust-rented == 'true' }}`,);
            expect(valueOfKey({
              lines: jobHeaderOf({ job: called, },),
              key: 'uses',
            },),).toBe('./.github/workflows/rust-checks-on-rented-machines.yml',);
            const calledText = called.lines.join('\n',);
            expect(calledText,).toContain('      check: closure-rust',);
            expect(calledText,).toContain(`      packages: \${{ needs.choose-checks.outputs.check-closure-rust-packages }}`,);
            /**
             The closure rule job that takes over the rented result or does the work itself.
             */
            const job = jobOf({ id: 'closure-rust', },);
            const jobText = job.lines.join('\n',);
            expect(jobText,).toContain(
              `      RUNS_HERE: \${{ matrix.rented != true || needs.closure-rust-rented-run.outputs.no-machine == 'true' }}`,
            );
            /**
             The step that runs the closure rule check.
             */
            const check = stepsOf({ job, },)
              .find(function isCheck(step: WorkflowStep,): boolean {
                return (step.fields.get('id',) ?? '') === 'closure-rust';
              },);
            const checkText = (check?.lines ?? []).join('\n',);
            expect(checkText,).toContain(`RENTED: \${{ env.RUNS_HERE != 'true' }}`,);
            expect(checkText,).toContain(`RENTED_RESULT: \${{ needs.closure-rust-rented-run.result }}`,);
            expect(checkText,).toContain(`RENTED_RECORD_STATE: \${{ needs.closure-rust-rented-run.outputs.record-state }}`,);
            /**
             The check chooser's outputs that publish the plan's rented answer.
             */
            const planHeader = jobHeaderOf({ job: jobOf({ id: CHECK_CHOOSER_JOB, },), },);
            expect(planHeader,).toContain(
              `      check-closure-rust-rented: \${{ steps.plan.outputs.check-closure-rust-rented }}`,
            );
          },
        },),
      ],
    },),
    //endregion The quick job's setup
    //region The record steps
    describe({
      name: "one record step per check",
      children: [
        it({
          name: 'names every check\'s record step exactly as the catalogue spells it, in the job that runs the check',
          fn: async () => {
            for (const check of CHECK_CATALOGUE) {
              /**
               The record steps the check's own job declares under its name.
               */
              const inJob = recordStepsOf({ job: jobOf({ id: check.job, },), },)
                .filter(function isThisCheck(record: { readonly check: PushCheck },): boolean {
                  return record.check.id === check.id;
                },);
              expect(inJob.length,).toBeGreaterThan(0,);
            }
          },
        },),
        it({
          name: 'guards each quick check\'s record by that check\'s own outcome, which is what a step\'s continue-on-error hides from the jobs API',
          fn: async () => {
            for (const check of QUICK_CHECKS) {
              /**
               The check's own on-success record step in the quick job.
               */
              const record = recordStepsOf({ job: jobOf({ id: QUICK_JOB, },), },)
                .filter(function isThisCheck(candidate: { readonly check: PushCheck },): boolean {
                  return candidate.check.id === check.id;
                },)
                .find(function isOnSuccess(candidate: { readonly step: WorkflowStep },): boolean {
                  return (candidate.step.fields.get('if',) ?? '').includes(`check-${check.id}-record == 'on-success'`,);
                },);
              expect(record,).toBeDefined();
              if (record === undefined) continue;
              /**
               What the step is guarded by.
               */
              const guard = record.step.fields.get('if',) ?? '';
              expect(guard,).toContain(`steps.${check.id}.outcome == 'success'`,);
              expect(guard,).toContain(`check-${check.id}-record == 'on-success'`,);
              expect(guard,).toContain('!cancelled()',);
            }
          },
        },),
        it({
          name: 'guards each heavy check\'s record by its own step outcome and by the plan selecting it',
          fn: async () => {
            for (const check of HEAVY_CHECKS) {
              /**
               The check's record steps in its own job.
               */
              const records = recordStepsOf({ job: jobOf({ id: check.job, },), },)
                .filter(function isThisCheck(candidate: { readonly check: PushCheck },): boolean {
                  return candidate.check.id === check.id;
                },);
              expect(records.length,).toBeGreaterThan(0,);
              for (const record of records) {
                /**
                 What the step is guarded by.
                 */
                const guard = record.step.fields.get('if',) ?? '';
                expect(guard,).toContain(`check-${check.id}-runs == 'true'`,);
                if ((check.id === 'oxlint-packages') || (check.id === 'closure-rust') || (check.id === 'package-tests')
                  || (check.id === 'browser-tests') || (check.id === 'rust-lint') || (check.id === 'rust-tests')
                  || (check.id === 'container-tests') || (check.id === 'fuzz')
                  || (check.id === 'guard-inspections')
                  || (check.id === 'windows-crate-tests') || (check.id === 'windows-firewall-tests')) {
                  // The record steps of the per-package checks record the packages that passed even when another
                  // package is red, so they run whenever the check's step wrote its state rather than only on a green
                  // outcome.
                  expect(guard,).toContain(`check-${check.id}-record != 'never'`,);
                  expect(guard,).toContain(`steps.${check.id}.outputs.record-state != ''`,);
                  expect(guard,).not.toContain(`steps.${check.id}.outcome == 'success'`,);
                }
                else {
                  expect(guard,).toContain(`check-${check.id}-record == 'on-success'`,);
                  expect(guard,).toContain(outcomeGuardOf({ check, },),);
                }
              }
            }
          },
        },),
        it({
          name: 'carries every check with a known pass forward in the check chooser\'s job right after the plan step, so a failed or cut-off job cannot lose it or invent one',
          fn: async () => {
            /**
             The check chooser job's steps, in the order the runner runs them.
             */
            const steps = stepsOf({ job: jobOf({ id: CHECK_CHOOSER_JOB, },), },);
            /**
             Where the carry steps must stand.
             */
            const planAt = steps.findIndex(function isPlan(step: WorkflowStep,): boolean {
              return (step.fields.get('id',) ?? '') === 'plan';
            },);
            expect(planAt,).toBeGreaterThanOrEqual(0,);
            for (const check of CHECK_CATALOGUE) {
              /**
               Every record step of this check in the check chooser's job.
               */
              const records = recordStepsOf({ job: jobOf({ id: CHECK_CHOOSER_JOB, },), },)
                .filter(function isThisCheck(candidate: { readonly check: PushCheck },): boolean {
                  return candidate.check.id === check.id;
                },);
              /**
               The check chooser job's carry record step for this check.
               */
              const carry = records.find(function isCarry(candidate) {
                return candidate.name.includes(`check-${check.id}-carry`,);
              },);
              expect(carry,).toBeDefined();
              if (carry === undefined) continue;
              expect(carry.step.fields.get('if',) ?? '',).toContain(`check-${check.id}-carry != ''`,);
              expect(carry.step.fields.get('if',) ?? '',).toContain('!cancelled()',);
              /**
               Where this carry step stands among the job's steps.
               */
              const carryAt = steps.findIndex(function sameStep(candidate: WorkflowStep,): boolean {
                return candidate.lines.join('\n',) === carry.step.lines.join('\n',);
              },);
              expect(carryAt,).toBeGreaterThan(planAt,);
            }
            // The carry steps stand immediately after the plan step and nothing else of the job follows them.
            expect(recordStepsOf({ job: jobOf({ id: CHECK_CHOOSER_JOB, },), },)
              .every(function isCarry(record) {
                return record.name.includes('-carry',);
              },),).toBe(true,);
            expect(steps.at(planAt + 1,)?.fields.get('name',),).toContain('record ');
            expect(steps.at(-1,)?.fields.get('name',),).toContain('record ');
          },
        },),
        it({
          name: 'carries every check step as continue-on-error, so a failed check stops no step behind it before the job\'s last step turns the job red',
          fn: async () => {
            for (const job of JOBS) {
              /**
               Every step of the job whose id is a check the catalogue knows.
               */
              const checkSteps = stepsOf({ job, },)
                .filter(function isCheckStep(step: WorkflowStep,): boolean {
                  return step.fields.get('id',) !== undefined;
                },);
              for (const step of checkSteps) {
                /**
                 The id the step publishes its outcome under, which is a check or a setup step.
                 */
                const id = step.fields.get('id',) ?? '';
                if (!CHECK_CATALOGUE.some(function isCheck(check: PushCheck,): boolean {
                  return check.id === id;
                },)) continue;
                expect(step.fields.get('continue-on-error',),).toBe('true',);
              }
            }
          },
        },),
      ],
    },),
    //endregion The record steps
    //region The names a job publishes and reads
    describe({
      name: 'the names a job publishes and reads',
      children: [
        it({
          name: 'publishes in its outputs only steps the job declares, so the last job never reads an outcome no step of that job reports',
          fn: async () => {
            /**
             Every output entry, in every job, that reads a step the job does not declare.
             */
            const missing: string[] = [];
            for (const job of JOBS) {
              /**
               The job's own fields, which end where its steps begin.
               */
              const header = jobHeaderOf({ job, },);
              /**
               Where the job's outputs key stands among them.
               */
              const keyAt = header.findIndex(function isOutputs(line: string,): boolean {
                return line.trim() === 'outputs:';
              },);
              if (keyAt === (-1)) continue;
              /**
               The ids of the steps the job declares, which is what `steps.<id>` can name.
               */
              const stepIds = new Set(stepsOf({ job, },)
                .flatMap(function idOf(step: WorkflowStep,): readonly string[] {
                  /**
                   The id the step publishes itself under, when it declares one.
                   */
                  const id = step.fields.get('id',);
                  return id === undefined ? [] : [id,];
                },),);
              for (const line of children({
                lines: header,
                keyAt,
              },)) {
                /**
                 One entry of the outputs block, at the indentation its entries stand at.
                 */
                if ((!line.startsWith('      ',)) || line.startsWith('       ',) || (line.trim() === '')) continue;
                /**
                 Where the entry's own name ends.
                 */
                const colonAt = line.indexOf(':',);
                if (colonAt <= 0) continue;
                /**
                 The entry's name, and the expression it reads.
                 */
                const name = line.slice(
                  0,
                  colonAt,
                )
                  .trim();
                const expression = line.slice(colonAt + 1,)
                  .trim();
                for (const referenced of stepsNamedIn({ text: expression, },)) {
                  if (!stepIds.has(referenced,)) missing.push(`${job.id}.${name} reads steps.${referenced}, which no step of that job declares`,);
                }
              }
            }
            expect(missing,).toEqual([],);
          },
        },),
        it({
          name: 'reads the plan and the other jobs only through an expression, because the runner fills in no bare name',
          fn: async () => {
            /**
             Every value that names a runner value without being an expression, which the runner would hand over as that
             literal text: run 47671949236 of the workflow handed the heavy Linux loop the twelve characters
             `needs.choose-checks` and the words after them, and the loop selected no task at all.
             */
            const bare: string[] = [];
            for (const line of LINES) {
              /**
               The line without its indentation.
               */
              const trimmed = line.trim();
              /**
               Where the line's own key ends.
               */
              const colonAt = trimmed.indexOf(':',);
              if (colonAt <= 0) continue;
              /**
               The value the key holds.
               */
              const value = trimmed.slice(colonAt + 1,)
                .trim();
              for (const lead of RUNNER_VALUE_LEADS) {
                if (value.startsWith(lead,)) bare.push(`${trimmed.slice(0, colonAt,)} holds ${value}`,);
              }
            }
            expect(bare,).toEqual([],);
          },
        },),
      ],
    },),
    //endregion The names a job publishes and reads
    //region The heavy jobs' conditions
    describe({
      name: "each heavy job's if",
      children: [
        it({
          name: 'reads nothing but the plan\'s own answers for the checks that job runs, and !cancelled(), never a check result',
          fn: async () => {
            for (const id of HEAVY_JOB_IDS) {
              /**
               The job.
               */
              const job = jobOf({ id, },);
              /**
               What the job starts on.
               */
              const guard = valueOfKey({
                lines: jobHeaderOf({ job, },),
                key: 'if',
              },);
              expect(guard,).toContain('!cancelled()',);
              /**
               The guard with the check chooser's own answers and the operators removed, which must leave nothing
               behind.
               */
              let rest = guard.replaceAll('!cancelled()', '',)
                .replaceAll('&&', '',)
                .replaceAll('||', '',)
                .replaceAll('${{', '',)
                .replaceAll('}}', '',)
                .replaceAll('(', '',)
                .replaceAll(')', '',);
              for (const check of HEAVY_CHECKS.filter(function isInJob(candidate: PushCheck,): boolean {
                return candidate.job === id;
              },)) {
                rest = rest.replaceAll(`needs.choose-checks.outputs.check-${check.id}-runs == 'true'`, '',);
              }
              expect(rest.trim(),).toBe('',);
            }
          },
        },),
        it({
          name: 'runs every check in its own job on the runner the catalogue names for that check\'s platform',
          fn: async () => {
            for (const check of CHECK_CATALOGUE) {
              /**
               The label this check declares, which is its platform's own unless the table above names the check.
               */
              const expected = RUNNER_OF_CHECK.get(check.id,)
                ?? RUNNER_OF_PLATFORM.get(check.platform,);
              /**
               What the job's `runs-on` says, a label or a choice of two machines whose first is the platform's own.
               */
              const runsOn = valueOfKey({
                lines: jobHeaderOf({ job: jobOf({ id: check.job, },), },),
                key: 'runs-on',
              },);
              expect(machinesChosenBy(runsOn,)[0] ?? runsOn,).toBe(expected,);
            }
          },
        },),
        it({
          name: 'publishes each of its checks\' own outcomes, which is how the last job compares the plan with the results',
          fn: async () => {
            for (const id of HEAVY_JOB_IDS) {
              /**
               The job's outputs.
               */
              const outputs = children({
                lines: jobHeaderOf({ job: jobOf({ id, },), },),
                keyAt: jobHeaderOf({ job: jobOf({ id, },), },).findIndex(function isKey(line: string,): boolean {
                  return line.trim() === 'outputs:';
                },),
              },);
              for (const check of HEAVY_CHECKS.filter(function isInJob(candidate: PushCheck,): boolean {
                return candidate.job === id;
              },)) {
                /**
                 The step that publishes the check's own outcome: the loop's step for a fast-subset task, and the check's
                 own step for every other check.
                 */
                const publisher = LOOPED_TASK_IDS.has(check.id,)
                  ? `steps.tasks.outputs.${check.id}-outcome`
                  : `steps.${check.id}.outcome`;
                /**
                 The static output names this check publishes its Namespace legs' outcomes under, or nothing when the check
                 publishes one outcome for its job.
                 */
                const mostNamespaceLegs = check.id === 'oxlint-packages'
                  ? MOST_NAMESPACE_LEGS_OXLINT
                  : (check.id === 'package-tests'
                    ? MOST_NAMESPACE_LEGS_PACKAGE_TESTS
                    : (((check.id === 'rust-lint') || (check.id === 'rust-tests')) ? MOST_NAMESPACE_LEGS : 0));
                if (mostNamespaceLegs > 0) {
                  const outcomeLines = outputs.filter(function isOutcomeName(line: string,): boolean {
                    return line.trim()
                      .startsWith(`${check.id}-outcome-`,);
                  },);
                  expect(outcomeLines,).toHaveLength(mostNamespaceLegs,);
                  for (let shard = 1; shard <= mostNamespaceLegs; shard += 1) {
                    expect(outputs,).toContain(
                      `      ${check.id}-outcome-${String(shard,)}: \${{ matrix.namespace == true && matrix.shard == ${String(shard,)} && ${publisher} || '' }}`,
                    );
                  }
                  expect(outputs.some(function isSingleName(line: string,): boolean {
                    return line.trim()
                      .startsWith(`${check.id}-outcome:`,);
                  },),).toBe(false,);
                }
                else {
                  expect(outputs,).toContain(`      ${check.id}-outcome: \${{ ${publisher} }}`,);
                }
              }
            }
          },
        },),
      ],
    },),
    //endregion The heavy jobs' conditions
    //region The desktop player tests judge
    describe({
      name: 'the desktop player tests judge',
      children: [
        it({
          name: 'fails and records no pass when the Mac job was skipped for the night while PUSH_CHECKS_ON_GITHUB_MACHINES is true',
          fn: async function skippedMacIsNoPass() {
            /**
             The job that carries the check's record.
             */
            const job = jobOf({ id: 'music-player-desktop-tests', },);
            /**
             The job's steps.
             */
            const steps = stepsOf({ job, },);
            /**
             The step that judges the called workflow's result.
             */
            const judge = steps.find(function isJudge(step: WorkflowStep,): boolean {
              return (step.fields.get('id',) ?? '') === 'music-player-desktop-tests';
            },);
            expect(judge,).toBeDefined();
            const judgeText = (judge?.lines ?? []).join('\n',);
            expect(judgeText,).toContain("(vars.PUSH_CHECKS_ON_GITHUB_MACHINES == 'true' && github.event_name == 'schedule') && 'failure' || needs.music-player-desktop-tests-run.result");
            /**
             The step that says why no pass is written.
             */
            const notice = steps.find(function isNotice(step: WorkflowStep,): boolean {
              return (step.fields.get('name',) ?? '') === 'Say why the desktop player tests did not run';
            },);
            expect(notice?.fields.get('if',),)
              .toBe(`\${{ vars.PUSH_CHECKS_ON_GITHUB_MACHINES == 'true' && github.event_name == 'schedule' }}`,);
            expect((notice?.fields.get('run',) ?? ''),).toContain('no pass is recorded');
            /**
             The record step of this check.
             */
            const record = recordStepsOf({ job, },)
              .find(function isThisCheck(candidate,) {
                return candidate.check.id === 'music-player-desktop-tests';
              },);
            expect(record?.step.fields.get('if',) ?? '',)
              .toContain("!(vars.PUSH_CHECKS_ON_GITHUB_MACHINES == 'true' && github.event_name == 'schedule')",);
          },
        },),
      ],
    },),
    //endregion The desktop player tests judge
    //region The small Linux host-evidence checks share one job
    describe({
      name: 'the four small Linux host-evidence checks',
      children: [
        it({
          name: 'share one Linux job with one checkout and setup, and each keeps its own plan guard, step and record',
          fn: async () => {
            /**
             The four checks of the former env-local-json, fs-id and readonly-semantic-bridge Linux jobs.
             */
            const ids = [
              'env-local-json-host',
              'env-local-json-container',
              'fs-id-linux',
              'semantic-bridge-linux',
            ];
            /**
             The job they run in.
             */
            const job = jobOf({ id: 'host-evidence-linux', },);
            /**
             What the job starts on.
             */
            const guard = valueOfKey({
              lines: jobHeaderOf({ job, },),
              key: 'if',
            },);
            for (const id of ids) {
              /**
               The catalogue's check of this id.
               */
              const check = CHECK_CATALOGUE.find(function isThis(candidate: PushCheck,): boolean {
                return candidate.id === id;
              },);
              expect(check?.job,).toBe('host-evidence-linux',);
              expect(guard,).toContain(`needs.choose-checks.outputs.check-${id}-runs == 'true'`,);
              /**
               Every record step of this check in the shared job.
               */
              const records = recordStepsOf({ job, },)
                .filter(function isThisCheck(candidate: { readonly check: PushCheck },): boolean {
                  return candidate.check.id === id;
                },);
              expect(records.length,).toBeGreaterThan(0,);
              for (const record of records) {
                /**
                 What the record step runs under.
                 */
                const condition = record.step.fields.get('if',) ?? '';
                expect(condition,).toContain(`check-${id}-record == 'on-success'`,);
                expect(condition,).toContain(`check-${id}-runs == 'true'`,);
                expect(condition,).toContain(`steps.${id}.outcome == 'success'`,);
              }
            }
            for (const oldId of ['env-local-json-host', 'env-local-json-container', 'fs-id-linux', 'semantic-bridge-linux']) {
              expect(JOBS.some(function isOldJob(candidate: WorkflowJob,): boolean {
                return candidate.id === oldId;
              },),).toBe(false,);
            }
          },
        },),
      ],
    },),
    //region The slow suites wired into the heavy Linux job
    describe({
      name: 'the bash-poke terminal suite and the real-tsrs integration suite',
      children: [
        it({
          name: 'gives the toml-edit fuzz step its own timeout sized from its measured successful run, so a hang ends that step and not the whole job',
          fn: async () => {
            /**
             The heavy Linux job's steps, in the order the runner runs them.
             */
            const steps = stepsOf({ job: jobOf({ id: 'heavy-linux', },), },);
            /**
             The step that runs the toml-edit fuzz smoke, the conformance suite and the coverage gate.
             */
            const step = steps.find(function isTomlEditFuzz(candidate: WorkflowStep,): boolean {
              return (candidate.fields.get('id',) ?? '') === 'toml-edit-fuzz';
            },);
            expect(step,).toBeDefined();
            expect(step?.fields.get('timeout-minutes',),).toBe('10',);
          },
        },),
        it({
          name: 'runs the expensive unit suites in the heavy Linux job only when the check chooser selects the check, and installs tmux and dbus before they start',
          fn: async () => {
            /**
             The heavy Linux job's steps, in the order the runner runs them.
             */
            const steps = stepsOf({ job: jobOf({ id: 'heavy-linux', },), },);
            /**
             The checks whose own steps run one package task each.
             */
            const expected = [
              ['expensive-unit-tests', '//package/monorepo-task/core-exec:test.expensive-unit-tests',],
            ] as const;
            for (const [id, task,] of expected) {
              /**
               The check's own step.
               */
              const step = steps.find(function isCheck(candidate: WorkflowStep,): boolean {
                return (candidate.fields.get('id',) ?? '') === id;
              },);
              expect(step,).toBeDefined();
              expect(step?.fields.get('if',) ?? '',).toContain(`needs.choose-checks.outputs.check-${id}-runs == 'true'`,);
              expect(step?.fields.get('continue-on-error',),).toBe('true',);
              expect(step?.fields.get('run',),).toBe(`pants --no-pantsd export-codegen ${task}`,);
            }
            /**
             The tmux and dbus install step, which runs on the runner image that has no tmux.
             */
            const tmuxAt = steps.findIndex(function isTmux(step: WorkflowStep,): boolean {
              return step.fields.get('name',) === 'Install tmux and dbus for the expensive unit suites';
            },);
            expect(tmuxAt,).toBeGreaterThanOrEqual(0,);
            /**
             Where the expensive unit suites step stands.
             */
            const suiteAt = steps.findIndex(function isSuite(step: WorkflowStep,): boolean {
              return (step.fields.get('id',) ?? '') === 'expensive-unit-tests';
            },);
            expect(suiteAt,).toBeGreaterThan(tmuxAt,);
            /**
             The tmux and dbus install step's own lines.
             */
            const tmux = steps[tmuxAt];
            expect(tmux?.fields.get('if',) ?? '',).toContain('needs.choose-checks.outputs.check-expensive-unit-tests-runs == \'true\'',);
            expect((tmux?.lines ?? []).join('\n',),).toContain('apt-get install --yes --no-install-recommends tmux dbus',);
          },
        },),
        it({
          name: 'runs the cargo-shadow test suite only when the check chooser selects it, after installing its tools, enabling user namespaces, starting a lingering user manager and giving it the io controller',
          fn: async () => {
            const job = jobOf({ id: 'cargo-shadow-suite', },);
            const steps = stepsOf({ job, },);
            expect(job.lines.join('\n',),).toContain('needs.choose-checks.outputs.check-cargo-shadow-suite-runs == \'true\'',);
            const heavy = jobOf({ id: 'heavy-linux', },).lines.join('\n',);
            expect(heavy,).not.toContain('cargo-shadow-suite');
            expect(heavy,).not.toContain('Give the cargo-shadow suite');
            const step = steps.find(function isCargoShadow(candidate: WorkflowStep,): boolean {
              return (candidate.fields.get('id',) ?? '') === 'cargo-shadow-suite';
            },);
            expect(step,).toBeDefined();
            expect(step?.fields.get('continue-on-error',),).toBe('true',);
            expect(step?.fields.get('run',),).toBe('node package/monorepo-task/core-exec/src/ci-push-checks-cargo-shadow-suite.ts',);
            const toolsAt = steps.findIndex(function isTools(candidate: WorkflowStep,): boolean {
              return candidate.fields.get('name',) === 'Install strace and sqlite3 for the cargo-shadow private-namespace tests';
            },);
            const namespaceAt = steps.findIndex(function isNamespace(candidate: WorkflowStep,): boolean {
              return candidate.fields.get('name',) === 'Disable AppArmor\'s unprivileged user namespace restriction for the cargo-shadow namespace tests';
            },);
            const delegationAt = steps.findIndex(function isDelegation(candidate: WorkflowStep,): boolean {
              return candidate.fields.get('name',) === 'Give the cargo-shadow suite\'s user manager the io controller';
            },);
            const managerAt = steps.findIndex(function isManager(candidate: WorkflowStep,): boolean {
              return candidate.fields.get('name',) === 'Give the cargo-shadow suite a lingering user manager';
            },);
            const managerEnvAt = steps.findIndex(function isManagerEnv(candidate: WorkflowStep,): boolean {
              return candidate.fields.get('name',) === 'Publish the lingering user manager\'s runtime directory and bus address';
            },);
            const suiteAt = steps.findIndex(function isSuite(candidate: WorkflowStep,): boolean {
              return (candidate.fields.get('id',) ?? '') === 'cargo-shadow-suite';
            },);
            expect(toolsAt,).toBeGreaterThanOrEqual(0,);
            expect(namespaceAt,).toBeGreaterThan(toolsAt,);
            expect(managerAt,).toBeGreaterThan(namespaceAt,);
            expect(delegationAt,).toBeGreaterThan(managerAt,);
            expect(managerEnvAt,).toBeGreaterThan(managerAt,);
            expect(suiteAt,).toBeGreaterThan(managerEnvAt,);
            expect((steps[toolsAt]?.lines ?? []).join('\n',),).toContain('apt-get install --yes --no-install-recommends strace sqlite3',);
            expect((steps[namespaceAt]?.lines ?? []).join('\n',),).toContain('sudo sysctl --write kernel.apparmor_restrict_unprivileged_userns=0',);
            expect(steps[delegationAt]?.fields.get('run',),).toBe('node package/monorepo-task/core-exec/src/ci-push-checks-cargo-shadow-user-manager-delegation.ts',);
            expect(steps[managerAt]?.fields.get('run',),).toBe('sudo loginctl enable-linger "$USER"',);
            expect(steps[managerEnvAt]?.fields.get('run',),).toBe('node package/monorepo-task/core-exec/src/ci-push-checks-cargo-shadow-user-manager.ts',);
          },
        },),
      ],
    },),
    //endregion The slow suites wired into the heavy Linux job
    //region The setup only the heavy jobs need
    describe({
      name: 'the setup that only the heavy jobs need',
      children: [
        it({
          name: 'gives each heavy job the Rust toolchain, the repository tools and the caches its own checks read, and no tool or cache another party needs',
          fn: async () => {
            /**
             The heavy Linux job's text.
             */
            const heavy = jobOf({ id: 'heavy-linux', },).lines.join('\n',);
            expect(heavy,).toContain('uses: ./.github/actions/rust-toolchain-setup',);
            expect(heavy,).not.toContain('components:',);
            expect(heavy,).toContain('tools: cargo-shadow',);
            expect(heavy,).not.toContain('nextest',);
            expect(heavy,).not.toContain('monochromatic-lint',);
            expect(heavy,).not.toContain('pkg-config',);
            expect(heavy,).toContain('path: .cache/cargo-shadow',);
            /**
             The cargo-shadow suite job's text.
             */
            const cargoShadow = textWithoutTheStoredCopy({ id: 'cargo-shadow-suite', },);
            expect(cargoShadow,).toContain('uses: ./.github/actions/rust-toolchain-setup',);
            expect(cargoShadow,).toContain('components: rustfmt',);
            expect(cargoShadow,).toContain('tools: nextest',);
            expect(cargoShadow,).toContain('pkg-config',);
            expect(cargoShadow,).not.toContain('monochromatic-lint',);
            expect(cargoShadow,).not.toContain('tools: cargo-shadow');
            expect(cargoShadow,).not.toContain('actions/cache/',);
            expect(jobOf({ id: QUICK_JOB, },).lines.join('\n',),).not.toContain('rust-toolchain-setup',);
            expect(jobOf({ id: QUICK_JOB, },).lines.join('\n',),).not.toContain('pkg-config',);
          },
        },),
        it({
          name: 'saves the trust cache only from main, so a branch never restores a cache main did not prove',
          fn: async () => {
            /**
             The trust cache's save step.
             */
            const save = stepsOf({ job: jobOf({ id: 'heavy-linux', },), },)
              .find(function isSave(step: WorkflowStep,): boolean {
                return step.fields.get('name',) === 'Save Rust trust cache';
              },);
            expect(save,).toBeDefined();
            expect(save?.fields.get('if',) ?? '',).toContain('github.ref == \'refs/heads/main\'',);
          },
        },),
      ],
    },),
    //endregion The setup only the heavy jobs need
    //region The Android app's Gradle build cache
    describe({
      name: 'the Android app\'s Gradle build cache',
      children: [
        it({
          name: 'restores by the fixed runner prefix before the check, trims and names the key after it, and saves only from main on the leg that fills the folder with both Rust codegen entries',
          fn: async () => {
            /**
             The Android job's steps, in the order the runner runs them.
             */
            const steps = stepsOf({ job: jobOf({ id: 'music-player-android-app', },), },);
            /**
             Where the Gradle downloads restore stands, which the release workflow shares with this job.
             */
            const downloadsAt = steps.findIndex(function isDownloads(step: WorkflowStep,): boolean {
              return step.fields.get('name',) === 'Restore Gradle dependencies and wrapper';
            },);
            /**
             Where each Gradle build cache step stands.
             */
            const restoreAt = steps.findIndex(function isRestore(step: WorkflowStep,): boolean {
              return step.fields.get('id',) === 'gradle-build-cache-restore';
            },);
            const prepareAt = steps.findIndex(function isPrepare(step: WorkflowStep,): boolean {
              return step.fields.get('run',) === 'node package/monorepo-task/core-exec/src/ci-push-checks-android-app-gradle-build-cache.ts prepare';
            },);
            const checkAt = steps.findIndex(function isCheck(step: WorkflowStep,): boolean {
              return step.fields.get('id',) === 'music-player-android-app';
            },);
            const keyAt = steps.findIndex(function isKey(step: WorkflowStep,): boolean {
              return step.fields.get('id',) === 'gradle-build-cache-key';
            },);
            const saveAt = steps.findIndex(function isSave(step: WorkflowStep,): boolean {
              return step.fields.get('name',) === 'Save the Gradle build cache';
            },);
            expect(downloadsAt,).toBeGreaterThanOrEqual(0,);
            expect(restoreAt,).toBeGreaterThan(downloadsAt,);
            expect(prepareAt,).toBeGreaterThan(restoreAt,);
            expect(checkAt,).toBeGreaterThan(prepareAt,);
            expect(keyAt,).toBeGreaterThan(checkAt,);
            expect(saveAt,).toBeGreaterThan(keyAt,);
            /**
             The restore step and its lines without indentation.
             */
            const restore = steps[restoreAt];
            expect(restore?.fields.get('if',) ?? '',).toContain('!cancelled()',);
            expect(restore?.fields.get('if',) ?? '',).toContain(`check-music-player-android-app-runs == 'true'`,);
            expect(restore?.fields.get('continue-on-error',),).toBe('true',);
            const restoreLines = (restore?.lines ?? []).map(function trimmed(line: string,): string {
              return line.trim();
            },);
            /**
             The fixed runner prefix the restore step takes the newest entry under.
             */
            const restorePrefix = `\${{ matrix.gradleFamily }}-\${{ runner.os }}-\${{ runner.arch }}-`;
            expect(restoreLines,).toContain('uses: actions/cache/restore@27d5ce7f107fe9357f9df03efb73ab90386fccae',);
            expect(restoreLines,).toContain('path: ~/.gradle/caches/build-cache-1',);
            expect(restoreLines,).toContain(`key: ${restorePrefix}`,);
            expect(restoreLines,).toContain('restore-keys: |',);
            expect(restoreLines.filter(function isPrefix(line: string,): boolean {
              return line === restorePrefix;
            },),).toHaveLength(1,);
            // A leg whose own family is still empty starts from the unit tests' leg's results.
            expect(restoreLines.at(restoreLines.indexOf(restorePrefix,) + 1,),).toBe(`music-player-gradle-build-v1-\${{ runner.os }}-\${{ runner.arch }}-`,);
            /**
             The prepare step and its condition.
             */
            const prepare = steps[prepareAt];
            expect(prepare?.fields.get('if',) ?? '',).toContain(`matrix.savesGradleBuildCache == true`,);
            expect(prepare?.fields.get('if',) ?? '',).toContain(`check-music-player-android-app-runs == 'true'`,);
            /**
             The key step, its condition, its restored key and its program.
             */
            const key = steps[keyAt];
            const keyCondition = key?.fields.get('if',) ?? '';
            expect(keyCondition,).toContain(`github.ref == 'refs/heads/main'`,);
            expect(keyCondition,).toContain(`matrix.savesGradleBuildCache == true`,);
            expect(keyCondition,).toContain(`steps.music-player-android-app.outcome == 'success'`,);
            expect(key?.fields.get('continue-on-error',),).toBe('true',);
            expect((key?.lines ?? []).join('\n',),).toContain(`RESTORED_KEY: \${{ steps.gradle-build-cache-restore.outputs.cache-matched-key }}`,);
            expect((key?.lines ?? []).join('\n',),).toContain(`GRADLE_FAMILY: \${{ matrix.gradleFamily }}`,);
            expect(key?.fields.get('run',),).toBe('node package/monorepo-task/core-exec/src/ci-push-checks-android-app-gradle-build-cache.ts',);
            /**
             The save step, its condition and its lines without indentation.
             */
            const save = steps[saveAt];
            const saveCondition = save?.fields.get('if',) ?? '';
            expect(saveCondition,).toContain(`github.ref == 'refs/heads/main'`,);
            expect(saveCondition,).toContain(`matrix.savesGradleBuildCache == true`,);
            expect(saveCondition,).toContain(`steps.music-player-android-app.outcome == 'success'`,);
            expect(saveCondition,).toContain(`steps.gradle-build-cache-key.outcome == 'success'`,);
            expect(saveCondition,).toContain(`steps.gradle-build-cache-key.outputs.changed == 'true'`,);
            const saveLines = (save?.lines ?? []).map(function trimmed(line: string,): string {
              return line.trim();
            },);
            expect(saveLines,).toContain('uses: actions/cache/save@27d5ce7f107fe9357f9df03efb73ab90386fccae',);
            expect(saveLines,).toContain('path: ~/.gradle/caches/build-cache-1',);
            expect(saveLines,).toContain(`key: \${{ steps.gradle-build-cache-key.outputs.key }}`,);
          },
        },),
      ],
    }),
    //endregion The Android app's Gradle build cache
    //region The nested compositor's build cache
    describe({
      name: 'the nested compositor\'s build cache',
      children: [
        it({
          name: 'hashes the source in the key, restores the build before the Rust tests step, and saves it only from main after a fresh build',
          fn: async () => {
            /**
             The Rust tests job's steps, in the order the runner runs them.
             */
            const steps = stepsOf({ job: jobOf({ id: 'rust-tests', },), },);
            /**
             Where the restore step stands.
             */
            const restoreAt = steps.findIndex(function isRestore(step: WorkflowStep,): boolean {
              return (step.fields.get('id',) ?? '') === 'compositor-cache-restore';
            },);
            /**
             Where the Rust tests step stands.
             */
            const testAt = steps.findIndex(function isTest(step: WorkflowStep,): boolean {
              return (step.fields.get('id',) ?? '') === 'rust-tests';
            },);
            /**
             Where the save step stands.
             */
            const saveAt = steps.findIndex(function isSave(step: WorkflowStep,): boolean {
              return step.fields.get('name',) === 'Save the nested compositor build';
            },);
            expect(restoreAt,).toBeGreaterThanOrEqual(0,);
            expect(testAt,).toBeGreaterThan(restoreAt,);
            expect(saveAt,).toBeGreaterThan(testAt,);
            /**
             The key both cache steps use.
             */
            const keyLine = `key: nested-compositor-v1-\${{ runner.os }}-\${{ runner.arch }}-\${{ hashFiles('.cargo/config.toml', 'chromapm.lock.json', 'package/nested-wayland-session/cli/BUILD', 'package/nested-wayland-session/cli/Cargo.toml', 'package/nested-wayland-session/cli/Cargo.lock', 'package/nested-wayland-session/cli/src/**') }}`;
            /**
             The restore step and its lines without indentation.
             */
            const restore = steps[restoreAt];
            const restoreLines = (restore?.lines ?? []).map(function trimmed(line: string,): string {
              return line.trim();
            },);
            expect(restoreLines,).toContain('uses: actions/cache/restore@27d5ce7f107fe9357f9df03efb73ab90386fccae',);
            expect(restoreLines,).toContain('path: package/nested-wayland-session/cli/target/release/monochromatic-nested-wayland-session',);
            expect(restoreLines,).toContain(keyLine,);
            // No restore-key prefix: a changed part must never restore an older build.
            expect(restoreLines.some(function isPrefix(line: string,): boolean {
              return line.startsWith('restore-keys:',);
            },),).toBe(false,);
            expect(restore?.fields.get('continue-on-error',),).toBe('true',);
            /**
             The save step, its condition and its lines without indentation.
             */
            const save = steps[saveAt];
            const condition = save?.fields.get('if',) ?? '';
            expect(condition,).toContain('github.ref == \'refs/heads/main\'',);
            expect(condition,).toContain('steps.rust-tests.outcome == \'success\'',);
            expect(condition,).toContain('steps.rust-tests.outputs.compositor-built == \'true\'',);
            expect(condition,).toContain('steps.compositor-cache-restore.outputs.cache-hit != \'true\'',);
            const saveLines = (save?.lines ?? []).map(function trimmed(line: string,): string {
              return line.trim();
            },);
            expect(saveLines,).toContain('uses: actions/cache/save@27d5ce7f107fe9357f9df03efb73ab90386fccae',);
            expect(saveLines,).toContain('path: package/nested-wayland-session/cli/target/release/monochromatic-nested-wayland-session',);
            expect(saveLines,).toContain(keyLine,);
            expect(steps.some(function isOurKeyStep(step: WorkflowStep,): boolean {
              return (step.fields.get('id',) ?? '') === 'compositor-cache';
            },),).toBe(false,);
          },
        },),
      ],
    },),
    //endregion The nested compositor's build cache
    //region The closure rule's stored tools
    describe({
      name: 'the closure rule\'s stored tools',
      children: [
        it({
          name: 'are fetched, built in a step of their own when none fit, and stored from main before a package is checked, under the same key and folders',
          fn: async () => {
            /**
             The closure rule job's steps, in the order the runner runs them.
             */
            const steps = stepsOf({ job: jobOf({ id: 'closure-rust', },), },);
            /**
             Where a step stands, by its name.
             */
            function placeOf(name: string,): number {
              return steps.findIndex(function isNamed(step: WorkflowStep,): boolean {
                return step.fields.get('name',) === name;
              },);
            }
            const keyAt = placeOf('Name the versions the closure rule\'s tools are built from',);
            const restoreAt = placeOf('Restore the closure rule\'s tools',);
            const buildAt = placeOf('Build the closure rule\'s tools when none are stored',);
            const saveAt = placeOf('Save the closure rule\'s tools',);
            const checkAt = placeOf('Check the selected Rust packages with the closure rule',);
            expect(keyAt,).toBeGreaterThanOrEqual(0,);
            expect([keyAt, restoreAt, buildAt, saveAt, checkAt,],).toEqual([keyAt, restoreAt, buildAt, saveAt, checkAt,].toSorted(function ascending(left, right,) {
              return left - right;
            },),);
            /**
             What a cache step stores and under which name, which both steps must say alike.
             */
            function storedBy(at: number,): readonly string[] {
              const lines = (steps[at]?.lines ?? []).map(function trimmed(line: string,): string {
                return line.trim();
              },);
              return lines.slice(
                lines.indexOf('path: |',),
                1 + lines.findIndex(function isKey(line: string,): boolean {
                  return line.startsWith('key: ',);
                },),
              );
            }
            const restored = storedBy(restoreAt,);
            expect(restored,).toEqual(storedBy(saveAt,),);
            expect(restored,).toContain('~/.dylint_drivers',);
            expect(restored,).toContain(`\${{ runner.temp }}/closure-rule-target/dylint`,);
            const keyLine = restored.find(function isKey(line: string,): boolean {
              return line.startsWith('key: ',);
            },) ?? '';
            // The Rust toolchain and the tools through the lock's rows, and the rule through its source.
            expect(keyLine,).toContain('steps.closure-tools-key.outputs.tool-rows',);
            expect(keyLine,).toContain('package/linter/monochromatic-lint-closure/src/**',);
            expect(keyLine,).toContain('package/linter/monochromatic-lint-closure/Cargo.lock',);
            expect(steps[restoreAt]?.lines
              .some(function isPrefix(line: string,): boolean {
                return line.trim()
                  .startsWith('restore-keys:',);
              },),).toBe(false,);
            expect(steps[restoreAt]?.fields
              .get('continue-on-error',),).toBe('true',);
            expect(steps[buildAt]?.fields
              .get('if',) ?? '',).toContain(`steps.closure-tools-restore.outputs.cache-hit != 'true'`,);
            expect(steps[saveAt]?.fields
              .get('if',) ?? '',).toContain(`github.ref == 'refs/heads/main'`,);
            expect(steps[saveAt]?.fields
              .get('if',) ?? '',).toContain(`steps.closure-tools-restore.outputs.cache-hit != 'true'`,);
            expect(steps[saveAt]?.fields
              .get('if',) ?? '',).toContain(`steps.closure-tools-build.outcome == 'success'`,);
          },
        },),
      ],
    },),
    //endregion The closure rule's stored tools
    //region The jobs whose machine the check chooser chooses
    describe({
      name: 'the jobs whose machine the check chooser chooses',
      children: [
        it({
          name: 'take a Namespace machine only when the matrix leg says so, prepare it before any other program, and keep a cache of their own',
          fn: async () => {
            for (const [id, tag,] of NAMESPACE_CACHE_TAG_OF_JOB) {
              /**
               The job.
               */
              const job = jobOf({ id, },);
              /**
               Its choice of machines.
               */
              const runsOn = valueOfKey({
                lines: jobHeaderOf({ job, },),
                key: 'runs-on',
              },);
              expect(runsOn,).toContain('(matrix.namespace != true)',);
              expect(machinesChosenBy(runsOn,)[1]?.startsWith('nscloud-',),).toBe(true,);
              expect(runsOn,).toContain(`"${tag}"`,);
              /**
               The job's steps from its checkout on; only the stored copy of the repository comes before it.
               */
              const [stored, checkout, prepared,] = stepsOf({ job, },);
              expect(stored?.fields.get('name',),).toBe(STORED_COPY_STEP,);
              expect(checkout?.fields.get('uses',)
                ?.startsWith('actions/checkout@',),).toBe(true,);
              expect(prepared?.fields.get('uses',),).toBe('./.github/actions/namespace-machine-setup',);
            }
          },
        },),
        it({
          name: 'takes the machines input with github as its default and hands it to the plan',
          fn: async () => {
            /**
             The input's own lines, from its key to the next input or the end of the block.
             */
            const inputAt = LINES.indexOf('      machines:',);
            expect(inputAt,).toBeGreaterThanOrEqual(0,);
            /**
             The input's block, ending at the next key of the same depth.
             */
            const block = children({
              lines: LINES,
              keyAt: inputAt,
            },);
            expect(block.join('\n',),).toContain('        default: github',);
            /**
             The plan step, whose environment reads the input.
             */
            const planSteps = stepsOf({ job: jobOf({ id: CHECK_CHOOSER_JOB, },), },);
            /**
             The plan step's environment lines.
             */
            const planText = planSteps
              .map(function linesOf(step: WorkflowStep,): string {
                return step.lines.join('\n',);
              },)
              .join('\n',);
            expect(planText,).toContain(`CI_PUSH_CHECKS_MACHINES: \${{ inputs.machines }}`,);
          },
        },),
        it({
          name: 'run every other job on a machine the matrix does not name',
          fn: async () => {
            for (const id of [QUICK_JOB, ...HEAVY_JOB_IDS,]) {
              if (NAMESPACE_CACHE_TAG_OF_JOB.has(id,)) continue;
              expect(valueOfKey({
                lines: jobHeaderOf({ job: jobOf({ id, },), },),
                key: 'runs-on',
              },),).not
                .toContain('matrix.namespace',);
            }
          },
        },),
      ],
    },),
    //endregion The jobs whose machine the check chooser chooses
    //region The step that turns a job red
    describe({
      name: 'the last step of each job with a check',
      children: [
        it({
          name: 'ends every job that runs a check with the step that names what failed, so a new job cannot leave a failed check green',
          fn: async () => {
            for (const id of [QUICK_JOB, ...HEAVY_JOB_IDS,]) {
              /**
               The job's last step, which must run whatever the steps before it did.
               */
              const last = stepsOf({ job: jobOf({ id, },), },).at(-1,);
              expect(last?.fields.get('run',),).toBe(GATE_RUN,);
              expect(last?.fields.get('if',),).toBe(`\${{ !cancelled() }}`,);
              const expected = NAMESPACE_CACHE_TAG_OF_JOB.has(id,)
                ? `\${{ matrix.namespace == true }}`
                : undefined;
              expect(last?.fields.get('continue-on-error',),).toBe(expected,);
              /**
               The step's whole text, which holds its environment block.
               */
              const text = (last?.lines ?? []).join('\n',);
              expect(text,).toContain(`CHECKS_RUN: \${{ needs.choose-checks.outputs.checks-run }}`,);
              expect(text,).toContain(`STEPS: \${{ toJSON(steps) }}`,);
            }
          },
        },),
        it({
          name: 'lets only the Android job say that another of its machines runs a check, on the machine without the linter',
          fn: async () => {
            for (const id of [QUICK_JOB, ...HEAVY_JOB_IDS,]) {
              /**
               The environment lines of the job's last step that name checks of another machine.
               */
              const said = (stepsOf({ job: jobOf({ id, },), },).at(-1,)?.lines ?? []).filter(function namesThem(line,): boolean {
                return line.includes('CHECKS_ELSEWHERE:',);
              },)
                .map(function trimmed(line,): string {
                  return line.trim();
                },);
              expect({ id, said, },).toStrictEqual({
                id,
                said: id === 'music-player-android-app'
                  ? [`CHECKS_ELSEWHERE: "\${{ matrix.linter != true && 'linter-kotlin' || '' }} \${{ matrix.composeFromSlint != true && 'compose-from-slint-kotlin-tests' || '' }}"`,]
                  : [],
              },);
            }
          },
        },),
        it({
          name: 'finds every check under the id that step looks for, a step of the check\'s own id or the loop\'s step',
          fn: async () => {
            for (const check of CHECK_CATALOGUE) {
              /**
               The ids of the steps the check's job declares.
               */
              const ids = stepsOf({ job: jobOf({ id: check.job, },), },).map(function idOf(step: WorkflowStep,): string {
                return step.fields.get('id',) ?? '';
              },);
              expect(ids,).toContain((check.job !== QUICK_JOB) && LOOPED_TASK_IDS.has(check.id,) ? 'tasks' : check.id,);
            }
          },
        },),
        it({
          name: 'can say how to run every check again, with the program and settings the check\'s own step runs',
          fn: async () => {
            for (const check of CHECK_CATALOGUE) {
              /**
               The step that runs the check, or nothing for a task of the loop.
               */
              const step = stepsOf({ job: jobOf({ id: check.job, },), },).find(function isCheckStep(candidate: WorkflowStep,): boolean {
                return candidate.fields.get('id',) === check.id;
              },);
              // A step that runs a list of tasks publishes the commands of the ones that failed.
              if ((step?.fields.get('run',) ?? '').endsWith('ci-push-checks-check-tasks.ts',)) continue;
              /**
               The command that step's failure is answered with.
               */
              const commands = repeatCommandsOf({
                check,
                published: '',
                since: 'whole-tree',
              },);
              expect(commands.length,).toBe(1,);
              if ((step === undefined) || NOT_THE_STEPS_OWN_COMMAND.has(check.id,)) continue;
              /**
               The command's words: the variables set in front of the program, then the program and its arguments.
               */
              const words = (commands[0] ?? '').split(' ',);
              /**
               Where the program's own name stands.
               */
              const programAt = words.findIndex(function isProgram(word: string,): boolean {
                return !word.includes('=',);
              },);
              expect(step.fields.get('run',),).toBe(words.slice(programAt,).join(' ',),);
              for (const assignment of words.slice(0, programAt,)) {
                /**
                 The variable's name and the value the command gives it.
                 */
                const [name, value,] = assignment.split('=',);
                /**
                 The step's whole text, which holds its environment block.
                 */
                const text = step.lines.join('\n',);
                expect(text,).toContain(name === 'SINCE' ? `SINCE: \${{ ` : `${String(name,)}: ${String(value,)}`,);
              }
            }
          },
        },),
      ],
    },),
    //endregion The step that turns a job red
    //region Which job each job waits for
    describe({
      name: 'which job each job waits for',
      children: [
        it({
          name: 'waits for the check chooser\'s job alone, except the quick job, the two publish starts and the status job, which also wait for the quick job',
          fn: async () => {
            /**
             What each job's `needs` must name.
             */
            const expected = new Map<string, readonly string[]>([
              [CHECK_CHOOSER_JOB, [],],
              [QUICK_JOB, ['choose-checks',],],
              ...HEAVY_JOB_IDS.map(function planOnly(id: string,): readonly [string, readonly string[]] {
                return [
                  id,
                  ['choose-checks', ...(CALLED_JOB_OF.get(id,) ?? []),],
                ];
              },),
              ...[...CALLED_JOB_OF.values(),].flat()
                .map(function planAlone(id: string,): readonly [string, readonly string[]] {
                  return [id, ['choose-checks',],];
                },),
              ['start-publish-after-package-tests', ['choose-checks', 'quick', 'package-tests', 'browser-tests',],],
              ['start-publish-after-the-other-package-checks', [
                'choose-checks', 'quick', 'package-tests', 'browser-tests', 'heavy-linux', 'host-evidence-linux',
              ],],
              [STATUS_JOB, JOBS.filter(function isNotStatus(job: WorkflowJob,): boolean {
                return job.id !== STATUS_JOB;
              },)
                .map(function idOf(job: WorkflowJob,): string {
                  return job.id;
                },),],
            ],);
            expect([...expected.keys(),].toSorted(),).toStrictEqual(JOBS.map(function idOf(job: WorkflowJob,): string {
              return job.id;
            },)
              .toSorted(),);
            for (const job of JOBS) {
              expect({
                job: job.id,
                needs: needsOf({ job, },).toSorted(),
              },).toStrictEqual({
                job: job.id,
                needs: (expected.get(job.id,) ?? []).toSorted(),
              },);
            }
          },
        },),
      ],
    },),
    //endregion Which job each job waits for
    //region The one status
    describe({
      name: 'the last job',
      children: [
        it({
          name: 'needs every other job, runs whatever they concluded, and gives the program the plan and each job\'s answer',
          fn: async () => {
            /**
             The status job.
             */
            const job = jobOf({ id: STATUS_JOB, },);
            expect(valueOfKey({
              lines: jobHeaderOf({ job, },),
              key: 'if',
            },),).toBe('always()',);
            /**
             The jobs it needs, which are every other job of the file.
             */
            const needs = children({
              lines: jobHeaderOf({ job, },),
              keyAt: jobHeaderOf({ job, },).findIndex(function isKey(line: string,): boolean {
                return line.trim() === 'needs:';
              },),
            },)
              .filter(function isItem(line: string,): boolean {
                return (!line.trim()
                  .startsWith('#',)) && line.trim()
                    .startsWith('-',);
              },)
              .map(function id(line: string,): string {
                return line.trim()
                  .slice(1,)
                  .trim();
              },);
            expect(needs.toSorted(),).toEqual(JOBS.filter(function isNotStatus(candidate: WorkflowJob,): boolean {
              return candidate.id !== STATUS_JOB;
            },)
              .map(function idOf(candidate: WorkflowJob,): string {
                return candidate.id;
              },)
              .toSorted(),);
            /**
             The step's environment, which is where the comparison's input arrives.
             */
            const step = stepsOf({ job, },)
              .find(function isComparison(candidate: WorkflowStep,): boolean {
                return (candidate.fields.get('run',) ?? '').endsWith('ci-push-checks-status.ts',);
              },);
            expect(step,).toBeDefined();
            expect(step?.fields.get('env',),).toBe('',);
            /**
             The step's whole text, which holds the environment block.
             */
            const text = (step?.lines ?? []).join('\n',);
            expect(text,).toContain(`PLAN: \${{ toJSON(needs.choose-checks.outputs) }}`,);
            // The status reads only the plan and each job's outputs and results; a job no longer waits in a group of
            // its own, so it reads no annotation and needs no token.
            expect(text,).not.toContain('GH_TOKEN');
            // The plan and quick jobs each report through their own result and outputs.
            // Built from the job's own name, as the last job builds it, so a renamed job cannot leave the old variable behind.
            expect(text,).toContain(`${jobVariableOf({
              job: CHECK_CHOOSER_JOB,
              suffix: '_RESULT',
            },)}: \${{ needs.${CHECK_CHOOSER_JOB}.result }}`,);
            expect(text,).toContain(`QUICK_RESULT: \${{ needs.quick.result }}`,);
            expect(text,).toContain(`QUICK_OUTPUTS: \${{ toJSON(needs.quick.outputs) }}`,);
            for (const id of HEAVY_JOB_IDS) {
              expect(text,).toContain(`${jobVariableOf({
                job: id,
                suffix: '_RESULT',
              },)}: \${{ needs.${id}.result }}`,);
              expect(text,).toContain(`${jobVariableOf({
                job: id,
                suffix: '_OUTPUTS',
              },)}: \${{ toJSON(needs.${id}.outputs) }}`,);
            }
          },
        },),
      ],
    },),
    //endregion The one status
    //region The scan's place
    describe({
      name: 'the forbidden-strings scan',
      children: [
        it({
          name: 'runs before every dependency install and gives the scan the baseline its own record settled',
          fn: async () => {
            /**
             The quick job's steps, in the order the runner runs them.
             */
            const steps = stepsOf({ job: jobOf({ id: QUICK_JOB, },), },);
            /**
             Where the scan runs, and where the first install of the job's dependencies runs.
             */
            const scanAt = steps.findIndex(function isScan(step: WorkflowStep,): boolean {
              return (step.fields.get('id',) ?? '') === 'forbidden-strings';
            },);
            const setupAt = steps.findIndex(function isSetup(step: WorkflowStep,): boolean {
              return (step.fields.get('uses',) ?? '').endsWith('pants-setup',);
            },);
            expect(scanAt,).toBeGreaterThan((-1),);
            expect(setupAt,).toBeGreaterThan((-1),);
            expect(scanAt,).toBeLessThan(setupAt,);
            /**
             The scan step's own environment.
             */
            const scan = (steps[scanAt]?.lines ?? []).join('\n',);
            expect(scan,).toContain(`FORBIDDEN_STRINGS_BASELINE: \${{ needs.choose-checks.outputs.check-forbidden-strings-since }}`,);
            expect(scan,).toContain(`FORBIDDEN_STRINGS_LIST: \${{ secrets.FORBIDDEN_STRINGS_LIST }}`,);
          },
        },),
      ],
    },),
    //endregion The scan's place
    //region The package-tests job's scanner install
    describe({
      name: 'the package-tests scanner install',
      children: [
        it({
          name: 'installs the scanner only for a leg whose packages need it, with the token on that step alone, and runs no test when the download fails',
          fn: async function packageTestsScannerInstall() {
            /**
             The package tests job.
             */
            const job = jobOf({ id: 'package-tests', },);
            /**
             The package tests job's steps, in the order the runner runs them.
             */
            const steps = stepsOf({ job, },);
            /**
             Where the scanner install step stands.
             */
            const installAt = steps.findIndex(function isInstall(step: WorkflowStep,): boolean {
              return (step.fields.get('run',) ?? '').endsWith('forbidden-strings-cli-install.ts',);
            },);
            expect(installAt,).toBeGreaterThanOrEqual(0,);
            /**
             The scanner install step.
             */
            const install = steps[installAt];
            expect(install?.fields.get('if',),).toBe(`\${{ steps.needs.outputs.scanner == 'yes' }}`,);
            expect(install?.fields.get('continue-on-error',),).toBeUndefined();
            /**
             The install step's whole text, which holds its environment block.
             */
            const installText = (install?.lines ?? []).join('\n',);
            expect(installText,).toContain(`GH_TOKEN: \${{ github.token }}`,);
            /**
             Every step of the job whose text names the token.
             */
            const tokenSteps = steps.filter(function namesToken(step: WorkflowStep,): boolean {
              return (step.lines ?? []).join('\n',)
                .includes('GH_TOKEN',);
            },);
            expect(tokenSteps.length,).toBe(1,);
            expect(tokenSteps[0]?.fields.get('name',),).toBe(install?.fields.get('name',),);
            /**
             Where the preparation the install reads its answer from runs, and where the tests run.
             */
            const prepareAt = steps.findIndex(function isPrepare(step: WorkflowStep,): boolean {
              return (step.fields.get('id',) ?? '') === 'needs';
            },);
            const testsAt = steps.findIndex(function isTests(step: WorkflowStep,): boolean {
              return (step.fields.get('id',) ?? '') === 'package-tests';
            },);
            expect(installAt,).toBeGreaterThan(prepareAt,);
            expect(installAt,).toBeLessThan(testsAt,);
            /**
             What the test step starts on.
             */
            const guard = steps[testsAt]?.fields.get('if',) ?? '';
            expect(guard,).toContain('!cancelled()',);
            expect(guard,).toContain(`needs.choose-checks.outputs.check-package-tests-runs == 'true'`,);
            expect(guard,).toContain(`steps.needs.outputs.scanner != 'yes' || steps.scanner-install.outcome == 'success'`,);
            // Both steps read the leg's machine group so a split leg reads only its own packages.
            for (const at of [prepareAt, testsAt,]) {
              expect((steps[at]?.lines ?? []).join('\n',),).toContain(`GROUP: \${{ matrix.group }}`,);
            }
          },
        },),
      ],
    },),
    //endregion The package-tests job's scanner install
    //region The history the check chooser deepens
    describe({
      name: 'the history the check chooser deepens',
      children: [
        it({
          name: 'checks out this commit without file contents and with every commit, and runs the plan after it',
          fn: async () => {
            /**
             The check chooser job's steps, in the order the file declares them.
             */
            const steps = stepsOf({ job: jobOf({ id: CHECK_CHOOSER_JOB, },), },);
            /**
             Where the checkout stands, so the order is part of the case.
             */
            const checkoutAt = steps.findIndex(function isCheckout(step: WorkflowStep,): boolean {
              return step.fields.get('name',) === CHECKOUT_STEP_NAME;
            },);
            /**
             Where the check chooser runs.
             */
            const planAt = steps.findIndex(function isPlan(step: WorkflowStep,): boolean {
              return step.fields.get('id',) === 'plan';
            },);
            expect(checkoutAt,).toBeGreaterThanOrEqual(0,);
            expect(planAt,).toBeGreaterThan(checkoutAt,);
            /**
             The checkout step's own lines, which hold its inputs one depth below `with:`.
             */
            const checkout = (steps[checkoutAt]?.lines ?? []).join('\n',);
            expect(checkout,).toContain('uses: actions/checkout@',);
            expect(checkout,).toContain('filter: blob:none',);
            // One commit at a time would leave a kept checkout commits whose parents a later plan misses.
            expect(checkout,).toContain('fetch-depth: 0',);
            expect(checkout,).toContain('persist-credentials: false',);
            expect((steps[planAt]?.fields.get('run',) ?? ''),).toBe(
              'node package/monorepo-task/core-exec/src/choose-which-checks-a-push-needs.ts',
            );
          },
        },),
        it({
          name: 'takes the checkout the last plan left before it checks out, on a Namespace machine alone, and empties it after a failed checkout',
          fn: async () => {
            /**
             The check chooser job's steps, in the order the file declares them.
             */
            const steps = stepsOf({ job: jobOf({ id: CHECK_CHOOSER_JOB, },), },);
            /**
             What each step is named.
             */
            const names = steps.map(function nameOf(step: WorkflowStep,): string {
              return step.fields.get('name',) ?? '';
            },);
            expect(names.slice(0, 4,),).toStrictEqual([
              'Take the checkout the last plan left',
              CHECKOUT_STEP_NAME,
              'Empty the kept folder after a failed checkout',
              'Check out this commit again after a failed download',
            ],);
            expect(names[4],).toBe('Pack what the last plans fetched',);
            expect((steps[4]?.lines ?? []).join('\n',),).toContain('continue-on-error: true',);
            expect((steps[0]?.lines ?? []).join('\n',),).toContain(`if: \${{ startsWith(runner.name, 'nsc-') }}`,);
            expect((steps[2]?.lines ?? []).join('\n',),)
              .toContain(`if: \${{ steps.checkout.outcome == 'failure' && startsWith(runner.name, 'nsc-') }}`,);
          },
        },),
        it({
          name: 'plans and ends a run on Namespace machines, and leaves the daily run, a fork and the way back to GitHub\'s',
          fn: async () => {
            for (const id of [
              CHECK_CHOOSER_JOB,
              'status',
            ]) {
              /**
               The machine the job asks for.
               */
              const runsOn = valueOfKey({
                lines: jobHeaderOf({ job: jobOf({ id, },), },),
                key: 'runs-on',
              },) ?? '';
              /**
               The machine when the condition holds, and the other one.
               */
              const [
                onGitHub,
                elsewhere = '',
                ...more
              ] = machinesChosenBy(runsOn,);
              expect(onGitHub,).toBe(RUNNER_OF_PLATFORM.get('linux',),);
              expect(elsewhere.startsWith('nscloud-ubuntu',),).toBe(true,);
              expect(more,).toStrictEqual([],);
              expect(runsOn,).toContain(
                "(github.event_name == 'schedule' || github.event.pull_request.head.repo.fork || vars.PUSH_CHECKS_ON_GITHUB_MACHINES == 'true')",
              );
            }
          },
        },),
      ],
    },),
    //endregion The history the check chooser deepens
    //region The check chooser's own record list
    describe({
      name: 'the plan',
      children: [
        it({
          name: 'publishes every answer the record steps and the heavy jobs read, so a job can never read a name the check chooser does not write',
          fn: async () => {
            /**
             The check chooser job's outputs, which publish the plan's answers by name.
             */
            const planHeader = jobHeaderOf({ job: jobOf({ id: CHECK_CHOOSER_JOB, },), },);
            const outputs = children({
              lines: planHeader,
              keyAt: planHeader.findIndex(function isKey(line: string,): boolean {
                return line.trim() === 'outputs:';
              },),
            },);
            for (const key of ['event', 'head', 'records', 'bounded', 'checks-run', 'checks-failed', 'quick-runs',]) {
              expect(outputs,).toContain(`      ${key}: \${{ steps.plan.outputs.${key} }}`,);
            }
            for (const check of CHECK_CATALOGUE) {
              for (const part of ['runs', 'since', 'record', 'carry', 'fail', 'reason',]) {
                expect(outputs,).toContain(`      check-${check.id}-${part}: \${{ steps.plan.outputs.check-${check.id}-${part} }}`,);
              }
            }
            expect(outputs,).toContain(`      check-oxlint-packages-matrix: \${{ steps.plan.outputs.check-oxlint-packages-matrix }}`,);
            expect(outputs,).toContain(`      check-closure-rust-packages: \${{ steps.plan.outputs.check-closure-rust-packages }}`,);
            expect(outputs,).toContain(`      check-closure-rust-matrix: \${{ steps.plan.outputs.check-closure-rust-matrix }}`,);
            /**
             The quick job's outputs, which publish its checks' own outcomes by name.
             */
            const quickHeader = jobHeaderOf({ job: jobOf({ id: QUICK_JOB, },), },);
            // An answer that is missing starts the job, so a plan that could not say it never leaves a quick check out.
            expect(valueOfKey({ lines: quickHeader, key: 'if', },),).toBe(`\${{ needs.choose-checks.outputs.quick-runs != 'false' }}`,);
            const quickOutputs = children({
              lines: quickHeader,
              keyAt: quickHeader.findIndex(function isKey(line: string,): boolean {
                return line.trim() === 'outputs:';
              },),
            },);
            for (const check of QUICK_CHECKS) {
              expect(quickOutputs,).toContain(`      ${check.id}-outcome: \${{ steps.${check.id}.outcome }}`,);
            }
          },
        },),
      ],
    },),
    //endregion The check chooser's own record list
  ],
},);
