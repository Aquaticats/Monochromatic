#!/usr/bin/env node

/**
 The step program of the `test-crate` job of `.github/workflows/cargo-publish.yml`, which runs one crate's tests before
 anything of the crate is attested, uploaded or released:

 - `plan`: say whether the crate's tests can run on a hosted runner, and write the output `runs` the next steps are
   gated on. For a crate no hosted runner can test it writes the record that says so and says it as a warning.
 - `test`: run the crate's test task through the runner of the Rust tests check, and write the record when it passed. A
   failing test, a test task that runs no test and a failing step before the tests end the step red and write nothing.

 Both read the job's matrix entry from `LEG`. The job holds no publishing credential.

 @example
 ```bash
 node package/monorepo-task/core-exec/src/crate-publish-test-step.ts test
 ```
 */

import {
  summaryLinesOf,
  type PackageTestOutcome,
} from './ci-push-checks-package-tests-run.ts';
import {
  redReasonOf,
  runStreamed,
  TASK_ENDS_ITSELF,
  type PackageTestRun,
} from './ci-push-checks-package-tests-task.ts';
import { testCrates, } from './ci-push-checks-rust-tests-run.ts';
import { crateTestTaskOf, } from './ci-push-checks-rust-tests-targets.ts';
import { crateRedReasonOf, } from './ci-push-checks-rust-tests-task.ts';
import {
  settleToolchain,
  skipGlobalZshCompletions,
} from './ci-push-checks-rust-tests-toolchain.ts';
import { cratePublishTestOf, } from './crate-publish-test-plan.ts';
import { speedTasksOf, } from './crate-publish-speed-tasks.ts';
import {
  legText,
  readLeg,
} from './crate-release-leg.ts';
import { writeTestedRecord, } from './crate-tested-record.ts';
import {
  appendToRunnerFile,
  runStep,
  say,
  sayOnStandardError,
  StepExitError,
} from './github-actions-step-support.ts';
import {
  PANTS_PROGRAM,
  pantsExportCodegenArgsOf,
} from './pants-task-invocation.ts';

/**
 Says whether the crate's tests run in this job. For a crate no hosted runner can test, writes the record that says why.

 @example
 ```ts
 await plan();
 ```
 */
async function plan(): Promise<void> {
  /**
   The job's facts.
   */
  const leg = readLeg();
  /**
   Crate under test.
   */
  const crate = legText({
    leg,
    key: 'crate',
  },);
  /**
   Whether its tests can run here, and through which task.
   */
  const planned = cratePublishTestOf({ folder: legText({
    leg,
    key: 'directory',
  },), },);
  if (planned.runs) say(`${crate} is tested through ${planned.task}.`,);
  else {
    say(`::warning::${crate} is published NOT TESTED by this run: ${planned.reason}`,);
    await writeTestedRecord({
      crate,
      notTestedBecause: planned.reason,
    },);
  }
  await appendToRunnerFile({
    variable: 'GITHUB_OUTPUT',
    text: `runs=${String(planned.runs,)}\n`,
  },);
}

/**
 Runs the crate's tests and writes the record when they passed.

 @throws {@link StepExitError} With status 1 when the crate is red

 @example
 ```ts
 await test();
 ```
 */
async function test(): Promise<void> {
  /**
   The job's facts.
   */
  const leg = readLeg();
  /**
   Crate under test.
   */
  const crate = legText({
    leg,
    key: 'crate',
  },);
  /**
   Its folder.
   */
  const folder = legText({
    leg,
    key: 'directory',
  },);
  /**
   Whether its tests can run here, and through which task.
   */
  const planned = cratePublishTestOf({ folder, },);
  if (!planned.runs) {
    sayOnStandardError(`::error::No hosted runner can test ${crate}, so the step before this one should have written its record: ${planned.reason}`,);
    throw new StepExitError(1,);
  }
  /**
   The checkout root.
   */
  const cwd = process.cwd();
  // A crate tested through another check's task is compiled where that check compiles it.
  await settleToolchain({
    cwd,
    buildsOutsideCheckout: planned.task === crateTestTaskOf({ folder, },),
  },);
  await skipGlobalZshCompletions(cwd,);
  /**
   What became of the crate.
   */
  const tried = await testCrates({
    folders: [folder,],
    cwd,
    runTest: async function runPublishTest(request,): Promise<PackageTestRun> {
      return await runStreamed({
        file: PANTS_PROGRAM,
        args: pantsExportCodegenArgsOf({ task: planned.task, },),
        cwd: request.cwd,
        // The task carries its own time limit; the step adds no shorter one.
        limitMilliseconds: TASK_ENDS_ITSELF,
      },);
    },
  },);
  /**
   The same, with the task that runs a red crate's tests again, which the summary's lines read.
   */
  const outcomes: readonly PackageTestOutcome[] = tried.map(function withTask(outcome,) {
    return {
      ...outcome,
      redTasks: outcome.verdict === 'passed' ? [] : [planned.task,],
    };
  },);
  for (const line of summaryLinesOf({ outcomes, },)) say(line,);
  if (outcomes.some(function isRed(outcome,) {
    return outcome.verdict !== 'passed';
  },)) {
    sayOnStandardError(`::error::The tests of ${crate} did not pass, so nothing of it is attested, uploaded or released in this run. Every other crate goes on.`,);
    throw new StepExitError(1,);
  }
  /**
   The crate's own speed check job, empty when its speed tasks run here.
   */
  const speedCheck = legText({
    leg,
    key: 'speedCheck',
  },);
  if (speedCheck !== '') say(`${crate} has its speed check in ${speedCheck}; this job runs none of its speed tasks.`,);
  else {
    /* oxlint-disable eslint/no-await-in-loop -- the speed tasks run one after another so no two heavy steps share the machine. */
    for (const {
      task,
      nextest,
    } of await speedTasksOf({
      folder,
      cwd,
    },)) {
      /**
       What the speed task left.
       */
      const run = await runStreamed({
        file: PANTS_PROGRAM,
        args: pantsExportCodegenArgsOf({ task, },),
        cwd,
        limitMilliseconds: TASK_ENDS_ITSELF,
      },);
      /**
       Why the speed task is red, or an empty string.
       */
      const reason = nextest ? crateRedReasonOf({ run, },) : redReasonOf({ run, },);
      if (reason !== '') {
        sayOnStandardError(`::error::The speed task ${task} of ${crate} did not pass: ${reason}, so nothing of it is attested, uploaded or released in this run.`,);
        throw new StepExitError(1,);
      }
      say(`The speed task ${task} of ${crate} passed.`,);
    }
    /* oxlint-enable eslint/no-await-in-loop */
  }
  await writeTestedRecord({
    crate,
    notTestedBecause: '',
  },);
}

/**
 The subcommands of this program.
 */
const STEPS: Readonly<Record<string, () => Promise<void>>> = {
  plan,
  test,
};

await runStep(async function cratePublishTestStep() {
  /**
   The step name the workflow passes as the first argument.
   */
  const name = process.argv[2] ?? '';
  /**
   The work this subcommand runs, when the name is one of the steps.
   */
  const work = STEPS[name];
  if (work === undefined) {
    sayOnStandardError(`::error::No step of this program is named ${JSON.stringify(name,)}; the steps are ${Object.keys(STEPS,)
      .join(', ',)}.`,);
    throw new StepExitError(1,);
  }
  await work();
},);
