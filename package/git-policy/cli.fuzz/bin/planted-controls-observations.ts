/**
 Runs each planted defect against the generator controls in a disposable sidecar copy.

 @module
 */

import {
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  NativeVerificationError,
  runCommand,
} from '../../cli/bin/native-verification-process.ts';
import {
  type Plant,
  plants,
} from './planted-table.ts';
import { sourceFileOfModule, } from './source-file-of-module.ts';

/**
 What the generator controls reported for one run; `status` is absent when a signal ended the run.
 */
export type ControlsOutcome = {
  readonly status?: number;
  readonly failed: readonly string[];
  readonly passed: number;
  readonly output: string;
};

/**
 What the controls observed for one planted defect.
 */
export type PlantObservation = {
  readonly name: string;
  readonly file: string;
  readonly edits: Plant['edits'];
  readonly status?: number;
  readonly failed: readonly string[];
  readonly noticed: boolean;
};

/**
 The nextest result lines of one kind.

 nextest prints `FAIL [ 0.012s] ( 3/38) <binary id> <test name>`, or `FAIL + LEAK [` when the failed test left a
 child process behind, and repeats each failure in its closing recap; the test name ends the line.

 @param output - run's combined output

 @param keyword - result kind

 @returns trimmed lines that start with the keyword and hold a `[`
 */
function resultLines({
  output,
  keyword,
}: {
  readonly output: string;
  readonly keyword: 'FAIL' | 'PASS';
}): string[] {
  return output.split('\n')
    .map(function trimmed(line) {
      return line.trim();
    })
    .filter(function isResult(line) {
      return line.startsWith(`${keyword} `) && line.includes('[');
    });
}

/**
 Run the generator controls in the disposable sidecar; report status and the failing control names.

 @param root - disposable copy of the repository inputs

 @returns exit status,
   the distinct failing test names, the number of passing tests and the combined output

 @example
 ```ts
 await controls({ root: '/scratch/copy' });
 ```
 */
export async function controls({ root, }: {
  readonly root: string;
},): Promise<ControlsOutcome> {
  /**
   The nextest run of the generator controls, whose failure is evidence the caller inspects.
   */
  const run = await runCommand({
    command: 'cargo',
    args: [
      'nextest',
      'run',
      '--lib',
      '--offline',
      '--locked',
    ],
    capture: true,
    allowFailure: true,
    cwd: join(
      root,
      'package/git-policy/cli.fuzz',
    ),
    env: {
      ...process.env,
      CARGO_TARGET_DIR: join(
        root,
        'target',
      ),
    },
  });
  /**
   Both streams of the run.
   */
  const output = `${run.stdout}\n${run.stderr}`;
  /**
   Name of every failure line's test, repeated where nextest repeats a failure in its recap.
   */
  const failedNames = resultLines({
    output,
    keyword: 'FAIL',
  })
    .map(function testName(line) {
      return line.slice(line.lastIndexOf(' ') + 1);
    });
  return {
    ...(run.status === undefined ? {} : { status: run.status, }),
    failed: [...new Set(failedNames)],
    passed: resultLines({
      output,
      keyword: 'PASS',
    })
      .length,
    output,
  };
}

/**
 Apply one plant's edits to its file text, refusing an edit that does not match exactly once.

 @param plant - plant

 @param file - the path the plant's file stands at, which the refusal names

 @param original - its file's text

 @returns the edited text

 @throws NativeVerificationError when an edit matches anything but exactly once
 */
function planted({
  plant,
  file,
  original,
}: {
  readonly plant: Plant;
  readonly file: string;
  readonly original: string;
}): string {
  return plant.edits
    .reduce(
    function applyEdit(
      text,
      edit
    ) {
      /**
       How many times the edit's text occurs, which must be exactly once.
       */
      const occurrences = text.split(edit.from)
        .length
        - 1;
      if (occurrences !== 1)
        throw new NativeVerificationError(`Planted control "${plant.name}" matches ${occurrences} times in ${file}; it must match exactly once.`);
      return text.replace(
        edit.from,
        edit.to,
      );
    },
    original,
    );
}

/**
 Plant one defect, run the controls, and put the file back.

 @param root - disposable copy

 @param evidence - evidence directory

 @param plant - defect

 @param index - defect's position, which names its log

 @returns what the controls observed
 */
async function runPlant({
  root,
  evidence,
  plant,
  index,
}: {
  readonly root: string;
  readonly evidence: string;
  readonly plant: Plant;
  readonly index: number;
}): Promise<PlantObservation> {
  /**
   The planted file inside the disposable copy, found by the module its crate declares: the finder answers the path from
   the tree's root, and the copy's root is joined back on, so no read or write can reach the repository the copy was made
   from.
   */
  const path = join(
    root,
    await sourceFileOfModule({
      root,
      crate: plant.crate,
      module: plant.module,
    },),
  );
  /**
   The file's text before the plant, written back afterwards.
   */
  const original = await readFile(
    path,
    'utf8',
  );
  await writeFile(
    path,
    planted({
      plant,
      file: path,
      original,
    }),
  );
  /**
   What the generator controls reported with the defect planted.
   */
  const run = await controls({ root });
  await writeFile(
    path,
    original,
  );
  // A compile error is not an observation: the plant must build and a named control must fail.
  /**
   Whether the controls failed and named at least one failing test.
   */
  const noticed = (run.status !== 0) && (run.failed
    .length
    > 0);
  await writeFile(
    join(
      evidence,
      `planted-${index}.log`,
    ),
    run.output,
  );
  console.log(`Planted defect "${plant.name}": ${noticed ? `noticed by ${run.failed
    .join(', ')}` : 'NOT noticed'}`);
  return {
    name: plant.name,
    file: path,
    edits: plant.edits,
    ...(run.status === undefined ? {} : { status: run.status, }),
    failed: run.failed,
    noticed,
  };
}

/**
 Plant each defect in table order. Each one starts after the previous one returned and restored its file,
 because every plant edits the same disposable copy.

 @param root - disposable copy

 @param evidence - evidence directory

 @returns one observation per defect

 @example
 ```ts
 for await (const result of observations({ root: '/scratch/copy', evidence: '/scratch/evidence' })) console.log(result.name);
 ```
 */
export async function* observations({
  root,
  evidence,
}: {
  readonly root: string;
  readonly evidence: string;
}): AsyncGenerator<PlantObservation> {
  for (const [
    index,
    plant,
  ] of plants.entries()) {
    yield runPlant({
      root,
      evidence,
      plant,
      index,
    });
  }
}
