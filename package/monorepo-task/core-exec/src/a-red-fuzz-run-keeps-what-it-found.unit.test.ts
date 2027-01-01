/**
 Holds the fuzz job of `push-checks.yml` to keeping the input a red run found: the machine is gone after the job, and
 another run may not find the same input again.

 @module
 */

import { readFile, } from 'node:fs/promises';
import {
  join,
  matchesGlob,
} from 'node:path';
import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { parse, } from 'yaml';

/**
 The repository root, which a test does not run from.
 */
const REPOSITORY_ROOT = fileURLToPath(new URL(
  '../../../../',
  import.meta.url,
),);

/**
 One step, with the fields these cases read.
 */
type Step = {
  readonly id?: string;
  readonly if?: string;
  readonly uses?: string;
  readonly with?: Readonly<Record<string, unknown>>;
};

/**
 The workflow, with the fields these cases read.
 */
type Workflow = {
  readonly jobs: Readonly<Record<string, { readonly steps: readonly Step[]; }>>;
};

/**
 The patterns of the folders Pants neither lists nor watches.

 @returns them as `pants.toml` writes them

 @example
 ```ts
 const ignored = await ignoredByPants();
 ```
 */
async function ignoredByPants(): Promise<readonly string[]> {
  /**
   The settings' text.
   */
  const text = await readFile(
    join(
      REPOSITORY_ROOT,
      'pants.toml',
    ),
    'utf8',
  );
  /**
   How the setting's line begins.
   */
  const lead = 'pants_ignore = ';
  /**
   The setting's value, which is a list of strings on one line.
   */
  const value = text.split('\n',)
    .find(function setsIt(line,): boolean {
      return line.startsWith(lead,);
    },)
    ?.slice(lead.length,);
  return JSON.parse(value ?? '[]',) as readonly string[];
}

/**
 The steps of the fuzz job.

 @returns them in the order the job runs them

 @example
 ```ts
 const steps = await fuzzSteps();
 ```
 */
async function fuzzSteps(): Promise<readonly Step[]> {
  /**
   The workflow's text.
   */
  const text = await readFile(
    join(
      REPOSITORY_ROOT,
      '.github/workflows/push-checks.yml',
    ),
    'utf8',
  );
  /**
   The workflow as GitHub reads it.
   */
  const workflow = parse(text,) as Workflow;
  return workflow.jobs.fuzz?.steps ?? [];
}

/**
 Whether a step uploads files.

 @param step - step to read

 @returns true for the upload action

 @example
 ```ts
 uploads({ uses: 'actions/upload-artifact@v1' });
 ```
 */
function uploads(step: Step,): boolean {
  return step.uses?.startsWith('actions/upload-artifact@',) ?? false;
}

/**
 Whether one of the upload's paths takes a file.

 @param paths - the paths the step names, where a folder stands for all it holds

 @param file - path from the repository root

 @returns true when the file is uploaded

 @example
 ```ts
 takes({ paths: ['package/a/'], file: 'package/a/b' });
 ```
 */
function takes({
  paths,
  file,
}: {
  readonly paths: readonly string[];
  readonly file: string;
},): boolean {
  return paths.some(function holds(path,): boolean {
    return matchesGlob(
      file,
      path.endsWith('/',) ? `${path}**` : path,
    );
  },);
}

await describe({
  name: 'what a red fuzz run found',
  children: [
    it({
      name: 'is uploaded after the fuzz step, and only when that step failed',
      fn: async () => {
        /**
         The job's steps.
         */
        const steps = await fuzzSteps();
        /**
         Where the tasks run.
         */
        const ran = steps.findIndex(function runsTheTasks(step,): boolean {
          return step.id === 'fuzz';
        },);
        /**
         Where the upload stands.
         */
        const uploaded = steps.findIndex(uploads,);
        expect(ran,).toBeGreaterThan(0,);
        expect(uploaded,).toBeGreaterThan(ran,);
        expect(steps[uploaded]?.if,).toBe(`\${{ !cancelled() && steps.fuzz.outcome == 'failure' }}`,);
      },
    },),
    it({
      name: 'is taken from both places a package keeps it in, without the corpora',
      fn: async () => {
        /**
         The upload.
         */
        const upload = (await fuzzSteps()).find(uploads,);
        /**
         The paths it names, one on each line.
         */
        const paths = String(upload?.with?.path,)
          .trim()
          .split('\n',);
        expect(takes({
          paths,
          file: 'package/xml-edit/core-rust.fuzz/artifacts/fuzz_parse_roundtrip/crash-1',
        },),).toBe(true,);
        /**
         Where a campaign in containers keeps what one target left.
         */
        const campaign = 'package/git-policy/cli.fuzz/target/verification/campaign-1/wrapper_controls';
        expect(takes({
          paths,
          file: `${campaign}/artifacts/crash-1`,
        },),).toBe(true,);
        expect(takes({
          paths,
          file: `${campaign}/stderr.log`,
        },),).toBe(true,);
        expect(takes({
          paths,
          file: `${campaign}/corpus/1`,
        },),).toBe(false,);
      },
    },),
    it({
      name: 'lies where Pants does not look, because a changed input starts the task again without end',
      fn: async () => {
        /**
         The folders Pants leaves alone. Its rules name them without the `/` an upload's path has at its end
         (`pants.toml` says why).
         */
        const paths = (await ignoredByPants()).map(function asAFolder(rule,): string {
          return rule.endsWith('/',) ? rule : `${rule}/`;
        },);
        expect(takes({
          paths,
          file: 'package/xml-edit/core-rust.fuzz/artifacts/fuzz_parse_roundtrip/crash-1',
        },),).toBe(true,);
        expect(takes({
          paths,
          file: 'package/xml-edit/core-rust.fuzz/corpus/fuzz_parse_roundtrip/1',
        },),).toBe(true,);
        expect(takes({
          paths,
          file: 'package/xml-edit/core-rust.fuzz/seed/fuzz_parse_roundtrip/1',
        },),).toBe(false,);
      },
    },),
  ],
},);
